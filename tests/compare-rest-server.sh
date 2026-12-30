#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
api=${UNJW_REST_API:-$repo/jakarta/ws/rs/jakarta.ws.rs-api/4.0.0/jakarta.ws.rs-api-4.0.0.jar}
annotations=$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar
javac --release 17 -cp "$api:$annotations" -d "$work/classes" tests/fixtures/RestServerProbe.java
bash tests/rmi-test-keys.sh "$work"
openssl pkcs12 -in "$work/classes/server.p12" -passin pass:unjw-fixture -nokeys -out "$work/server.pem"
jar cfe "$work/app.jar" RestServerProbe -C "$work/classes" .
if [[ ${1:-} == --profile ]]; then
    UNJW_MEASURE_DIR="$work" cargo test --offline --locked --lib \
        size_profile::standalone_rest_code_sizes -- --ignored --nocapture
    images=(reflection direct)
else
    target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    images=(app)
    if [[ ${1:-} == --fallback ]]; then
        # Verify both prelinked interface defaults and reflective bridge selection.
        cat > "$work/DefaultRoute.java" <<'JAVA'
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
public interface DefaultRoute {
    @GET @Path("interface") default String inheritedRoute() { return "default-method"; }
}
JAVA
        sed 's/class Resource extends Parent {/class Resource extends Parent implements DefaultRoute {/' \
            tests/fixtures/RestServerProbe.java > "$work/RestServerProbe.java"
        javac --release 17 -cp "$api:$annotations" -d "$work/classes" "$work/DefaultRoute.java" "$work/RestServerProbe.java"
        jar cfe "$work/default.jar" RestServerProbe -C "$work/classes" .
        target/debug/unjw wasm --java-version 25 "$work/default.jar" -o "$work/default.wasm"
        # A class implementation suppresses the annotated interface default.
        # A covariant return creates a public synthetic bridge in Resource.
        sed -i '/^public interface DefaultRoute {/a\    @GET @Path("suppressed") default String ping() { return "hidden"; }\n    Object bridge();' "$work/DefaultRoute.java"
        sed -i '/class Resource extends Parent implements DefaultRoute {/a\        public String bridge() { return "unused"; }' "$work/RestServerProbe.java"
        javac --release 17 -cp "$api:$annotations" -d "$work/classes" "$work/DefaultRoute.java" "$work/RestServerProbe.java"
        jar cfe "$work/fallback.jar" RestServerProbe -C "$work/classes" .
        target/debug/unjw wasm --java-version 25 "$work/fallback.jar" -o "$work/fallback.wasm"
        test "$(wc -c < "$work/default.wasm")" -lt "$(wc -c < "$work/fallback.wasm")"
        images+=(default fallback)
    fi
fi
for image in "${images[@]}"; do
wc -c "$work/$image.wasm"
python3 -u - "$work" "$image" "${1:-}" <<'PYTHON'
import http.client, select, socket, ssl, subprocess, sys, time
work = sys.argv[1]
def command(mode, grant):
    return ["target/debug/unjw","run","--allow-dir","","--allow-incoming",grant,work+"/"+sys.argv[2]+".wasm","--",mode]
for mode in ["http","tls"]:
    start=time.monotonic()
    p = subprocess.Popen(command(mode, "127.0.0.1"), stdout=subprocess.PIPE, text=True)
    try:
        assert select.select([p.stdout], [], [], 480)[0], "startup timeout"
        ready = p.stdout.readline().strip()
        assert ready.startswith("ready "), ready
        print(mode,"ready in",round(time.monotonic()-start,1),"seconds")
        port = int(ready.split()[1])
        context = ssl.create_default_context(cafile=work+"/server.pem")
        def request(path, data=None, chunked=False, method=None):
            c = (http.client.HTTPSConnection("127.0.0.1",port,timeout=25,context=context)
                 if mode=="tls" else http.client.HTTPConnection("127.0.0.1",port,timeout=25))
            c.request(method or ("GET" if data is None else "POST"),"/api/"+path,body=data,
                headers={"X-Tag":"probe"}, encode_chunked=chunked)
            response = c.getresponse()
            result = response.status, response.read(), response.headers
            c.close()
            return result
        # Complete TLS before stalling the POST. This probes the body
        # reception queue independently of parallel TLS handshakes.
        conn = socket.create_connection(("127.0.0.1",port),timeout=5)
        with (context.wrap_socket(conn,server_hostname="127.0.0.1") if mode=="tls" else conn) as slow:
            slow.sendall(b"POST /api/class/message HTTP/1.1\r\nHost: localhost\r\nContent-Length: 8\r\n\r\na")
            other=(http.client.HTTPSConnection("127.0.0.1",port,timeout=5,context=context)
                   if mode=="tls" else http.client.HTTPConnection("127.0.0.1",port,timeout=5))
            other.request("GET","/api/class/ping")
            response=other.getresponse()
            assert (response.status,response.read())==(200,b"pong")
            other.close()
            slow.sendall(b"bcdefgh")
            response=http.client.HTTPResponse(slow)
            response.begin()
            assert response.status==201,response.status
            assert response.read()==b"abcdefgh"
            response.close()
        print("PASS",mode,"standalone concurrent receive")
        expected=(200,b"default-method") if sys.argv[2] in ("default","fallback") else (404,b"")
        assert request("class/interface")[:2]==expected
        assert request("class/suppressed")[:2]==(404,b"")
        for path,methods in [("class/ping",{"GET","HEAD","OPTIONS"}),
                             ("class/item/41",{"GET","HEAD","OPTIONS"}),
                             ("class/message",{"POST","OPTIONS"})]:
            for method,expected in [("OPTIONS",200),("DELETE",405)]:
                status,body,headers=request(path,method=method)
                allowed={m.strip() for h in headers.get_all("Allow",[]) for m in h.split(",")}
                assert (status,body,allowed)==(expected,b"",methods), (path,method,status,body,headers)
        assert request("hidden",method="OPTIONS")[:2]==(404,b"")
        assert request("class/ping",method="HEAD")[:2]==(200,b"")
        assert request("class/item/41",method="HEAD")[:2]==(200,b"")
        status,body,headers=request("class/explicit",method="HEAD")
        assert (status,body,headers.get("X-Tag"))==(202,b"","explicit")
        assert request("class/explicit",method="OPTIONS")[:2]==(200,b"options")
        print("PASS",mode,"implicit and explicit HEAD/OPTIONS and 405 Allow")
        status,body,headers=request("class/message","café".encode())
        assert (status,body)==(201,"café".encode()), (status,body)
        assert headers.get_all("X-Tag")==["one","two"], headers
        for path,expected in [("general",(410,b"")),("specific",(422,b"specific")),
                              ("specific",(204,b"")),("specific",(500,b""))]:
            actual=request("class/"+path)[:2]
            assert actual==expected, (path,actual,expected)
        print("PASS",mode,"registered exception mappers, priority, null and mapper failure")
        status,body,headers=request("class/problem")
        assert (status,body,headers.get("X-Problem"))==(409,b"retry","conflict"), (status,body,headers)
        for path,expected in [("class/broken",500),("class/header",400),
                              ("class/numeric/nan",404),("class/many?n=1&n=bad",404)]:
            status,body,_=request(path)
            assert (status,body)==(expected,b""), (path,status,body)
        assert request("class/numeric/42")[:2]==(200,b"42")
        print("PASS",mode,"exception response and conversion errors")
        status,body,headers=request("class/generic")
        assert (status,body,headers.get_content_type())==(200,bytes([0,255,42]),"application/octet-stream")
        status,body,headers=request("class/empty")
        assert (status,body,headers.get("X-Tag"))==(202,b"","empty"), (status,body,headers)
        raw=bytes([0,128,255,1,2,3,4,5])
        status,body,headers=request("class/raw",raw)
        assert (status,body,headers.get_content_type())==(200,raw,"application/octet-stream"), (status,body,headers)
        limit=8 if mode=="tls" else 2*1024*1024
        assert request("class/raw",b"a"*(limit+1))[0]==413
        assert request("class/raw",iter([b"a"*limit,b"b"]),True)[0]==413
        assert request("class/received")[:2]==(200,b"1")
        print("PASS", mode, "response status, repeated headers, text, binary and body limits")
        for path,status,body in [("class/ping",200,"pong"),("hidden",404,""),
                ("class/many",200,"[]/0/[]/[fallback]"),
                ("class/many?q=z&q=a&q=z&n=12&n=2&n=12",200,"[z, a, z]/2/[2, 12]/[fallback]"),
                ("class/inherited",200,"parent"),("class/shadowed",404,""),
                ("class/item/special",200,"exact"),("class/item/%E6%97%A5+a",200,"item:日+a"),
                ("class/item/41?q=a+b%2Bc",200,"42/a b+c/probe"),
                ("class/item/17",200,"18/default/probe"),
                ("count",200,"counter-1"),("count/argument?value=8",200,"1:9"),
                ("count/argument",200,"1:5"),("count/argument?value=no",404,""),
                ("count",200,"counter-2")]:
            code,content,_ = request(path)
            result = code,content.decode()
            assert result==(status,body), (path,result)
        if mode=="http":
            waiting=[]
            try:
                for _ in range(256):
                    partial=socket.create_connection(("127.0.0.1",port),timeout=5)
                    waiting.append(partial)
                    partial.sendall(b"GET /api/class/ping HTTP/1.1\r\nHost: localhost\r\n")
                with socket.create_connection(("127.0.0.1",port),timeout=5) as stop:
                    stop.sendall(b"GET /api/class/stop HTTP/1.1\r\nHost: localhost\r\n\r\n")
                    assert not select.select([stop],[],[],.2)[0], "257th connection bypassed the queue"
                    waiting.pop().close()
                    reply=http.client.HTTPResponse(stop)
                    reply.begin()
                    assert (reply.status,reply.read())==(200,b"stopped")
                    reply.close()
                    assert p.wait(timeout=5)==0
                print("PASS 256 pending receives, queue admission and cancellation on stop")
            finally:
                for partial in waiting:
                    partial.close()
        else:
            # Stopping an HTTPS listener must cancel stalled reads instead
            # of waiting for their ten-second read deadline.
            with socket.create_connection(("127.0.0.1",port),timeout=5) as raw_socket:
                with context.wrap_socket(raw_socket,server_hostname="127.0.0.1") as partial:
                    partial.sendall(b"POST /api/class/message HTTP/1.1\r\nHost: localhost\r\nContent-Length: 8\r\n\r\na")
                    start=time.monotonic()
                    assert request("class/stop")[:2]==(200,b"stopped")
                    assert p.wait(timeout=5)==0
                    assert time.monotonic()-start < 8, "HTTPS stop waited for a stalled request"
                    assert partial.recv(1)==b"", "HTTPS reader still connected"
            print("PASS HTTPS cancellation on stop")
        assert p.wait(timeout=20)==0
        with socket.socket() as s:
            assert s.connect_ex(("127.0.0.1",port))!=0
        print("PASS",mode,"standalone listener, port conflict, explicit routes, singleton and stop")
    finally:
        if p.poll() is None:
            p.kill()
            p.wait()
assert subprocess.check_output(command("deny",""),text=True,timeout=480).strip()=="denied"
print("PASS standalone incoming denied")
PYTHON
done
