"""Check REST contracts and compare shared cases on OpenJDK and Wasmtime."""
import http.client
import os
import re
import subprocess
import sys
import tempfile
import time

classpath, cli, *modules = sys.argv[1:]
form = {"Content-Type": "application/x-www-form-urlencoded"}
# Assert the binding contract directly, independently of the comparison server.
# Each entry pairs a request with its expected response entity on success.
contract = [
    (("GET", "/api/books/many-cookies", {"Cookie": "key=one; other=z; key=two"}, 200), b"[one, two]"),
    (("GET", "/api/books/many-immutable?n=2&n=4", {}, 200), b"immutable"),
    (("POST", "/api/books/many-form?n=a&n=b", form, 200, b"n=1&n=2"), b"[a, b]:[1, 2]"),
    # Jakarta REST 4.0 §3.7.2 step 2(f) ranks explicit patterns ahead
    # of default captures. Jersey 4.0.0 selects the generic route here.
    (("GET", "/api/books/codes/0042", {}, 200), b"number:42"),
    (("GET", "/api/books/cookie", {}, 200), b"null:2"),
    (("GET", "/api/books/cookie", {"Cookie": "user=Alice; id=12"}, 200), b"Alice:12"),
    (("GET", "/api/books/cookie", {"Cookie": 'user="Bob"; id=3'}, 200), b"Bob:3"),
    (("GET", "/api/books/cookie", {"Cookie": "user=Bob; user=Ann"}, 200), b"Bob:2"),
    (("GET", "/api/books/cookie", {"Cookie": "user=Bob%2BLee; id=bad"}, 400), None),
    (("GET", "/api/books/cookie", {"Cookie": "user=Bob%2BLee"}, 200), b"Bob%2BLee:2"),
    (("POST", "/api/books/form?name=URL", form, 200, b"name=Body&count=3"), b"URL:Body:3:anon"),
    (("POST", "/api/books/form?name=URL&name=next", form, 200, b"name=first&name=other"), b"URL:first:1:anon"),
    (("POST", "/api/books/form", {"Content-Type": "application/x-www-form-urlencoded;charset=ISO-8859-1"}, 200, b"name=caf%E9"), "null:café:1:anon".encode()),
    (("POST", "/api/books/form?name=URL", form, 200, b"count=2"), b"URL:null:2:anon"),
    (("POST", "/api/books/form", form, 200, b"name=%E6%9D%B1+%2B&name=second"), "null:東 +:1:anon".encode()),
    (("POST", "/api/books/form", {**form, "Cookie": "user=Tom"}, 200, b"name="), b"null::1:Tom"),
    (("POST", "/api/books/form", form, 200, b""), b"null:null:1:anon"),
    (("POST", "/api/books/form", form, 400, b"count=bad"), None),
    (("POST", "/api/books/form", form, 400, b"name=%ZZ"), None),
    (("POST", "/api/books/form", {"Content-Type": "text/plain"}, 415, b"name=Bob"), None),
    (("GET", "/api/books/format", {"Accept": "text/plain;q=0, */*"}, 200), b'{"format":"json"}'),
    (("GET", "/api/books", {"Accept": "text/plain;q=0, */*"}, 406), None),
    (("GET", "/api/books/decimal?limit=3", {}, 200), b"0.0:0.0:3:0:null"),
    (("GET", "/api/books/numbers/90", {"X-Count": ""}, 400), None),
    (("GET", "/api/books?q=", {}, 200), b":1"),
    (("GET", "/api/books/custom/bob?shelf=", {}, 200), b"ctor-factory-bob:value-:PAPER:null:2"),
    (("GET", "/api/books/custom/bob?shelf=&cover=", {}, 404), None),
    (("GET", "/api/books/decimal?limit=&letter=", {}, 404), None),
    (("GET", "/api/books/numbers/90?small=&visible=", {}, 404), None),
    (("GET", "/api/books/numbers/90?page=", {}, 404), None),
    (("GET", "/api/books/decimal?opt=", {}, 404), None),
    (("GET", "/api/books/choice", {"Accept": "text/html;q=0"}, 406), None),
]
requests = [
    ("GET", "/api/books/matrix/blue", {}, 200),
    ("GET", "/api/books/matrix/blue;tag=one;tag=two;rev=4;flag?tag=query", {}, 200),
    ("GET", "/api/books/matrix;tag=old/blue;tag=new;tag=a+b", {}, 200),
    ("GET", "/api/books/matrix/blue;tag=a%3Bb%3Dc;tag=%E6%9D%B1;flag=", {}, 200),
    ("GET", "/api/books/matrix/blue;rev=invalid", {}, 404),
    ("GET", "/api/books/wire-segment/a%2Bb?q=a+b", {}, 200),
    ("GET", "/api/books/wire-expression/%F0%9F%98%80-%E7%8C%AB%2B-end", {}, 200),
    ("POST", "/api/books/wire-form", form, 200, b"s=a%2Bb+x&s=z&s=%26%3D"),
    ("GET", "/api/books/raw;name=a%3Db;tag=x%20y;tag=a+b?q=x%26y&q=a+b&value=%2B", {}, 200),
    ("GET", "/api/books/raw", {}, 200),
    ("GET", "/api/many-ctor?id=17&id=9000000000&id=17", {}, 200),
    ("GET", "/api/many-ctor", {}, 200),
    ("GET", "/api/books/many/42?tag=a&tag=b+c&tag=a&n=20&n=3&n=20", {"X-Count": "12"}, 200),
    ("GET", "/api/books/many/9", {}, 200),
    ("GET", "/api/books/many/1?tag=x%26y&tag=%E6%9D%B1%E4%BA%AC", {}, 200),
    ("GET", "/api/books/many/3?n=1&n=bad", {}, 404),
    ("GET", "/api/books/many/3", {"X-Count": "bad"}, 400),
    ("GET", "/api/books/many-bean?label=a&label=b&cover=PAPER&cover=HARD", {}, 200),
    ("GET", "/api/books/many-bean?label=a&label=invalid", {}, 404),
    ("POST", "/api/books/many-form", form, 200, b"n=10&n=30&n=10"),
    ("POST", "/api/books/many-form", form, 400, b"n=10&n=bad"),
    ("GET", "/api/books/response/stock", {}, 410),
    ("GET", "/api/books/response/state", {}, 412),
    ("GET", "/api/books/mapper-failure", {}, 500),
    ("GET", "/api/books/response/conflict", {}, 409),
    ("GET", "/api/books/response/failure", {}, 422),
    ("GET", "/api/books/response/ignored", {}, 204),
    ("GET", "/api/books/response/created", {}, 201),
    ("GET", "/api/books/response/absent", {}, 404),
    ("GET", "/api/books/response/empty", {}, 204),
    ("GET", "/api/books/response/bytes", {}, 200),
    ("GET", "/api/books/response/stream", {}, 200),
    ("GET", "/api/books/response/generic", {}, 200),
    ("GET", "/api/books/response/json", {}, 200),
    ("GET", "/api/books/java-pattern/abc/zz/end", {}, 200),
    ("GET", "/api/books/java-pattern/xyz/zz/end", {}, 404),
    ("GET", "/api/books/java-pattern/abc/yz/end", {}, 404),
    ("GET", "/api/books/number/0042", {}, 200),
    ("GET", "/api/books/number/7", {}, 404),
    ("GET", "/api/books/number/12345", {}, 404),
    ("GET", "/api/books/codes/7", {}, 200),
    ("GET", "/api/books/codes/north", {}, 200),
    ("GET", "/api/books/codes/12345", {}, 200),
    ("GET", "/api/books/codes/eu/2025-09.txt", {}, 200),
    ("GET", "/api/books/codes/us/2025-9.txt", {}, 404),
    ("GET", "/api/books/codes/us/2025-09Xtxt", {}, 404),
    ("GET", "/api/books/files/lib/path/a.jar/info", {}, 200),
    ("GET", "/api/books/files/lib/path/a.jar/missing", {}, 404),
    ("GET", "/api/books/edition/v3/part-12", {}, 200),
    ("GET", "/api/books/edition/v3/part-abc", {}, 404),
    ("GET", "/api/collections/one/items/42", {"Accept": "text/plain"}, 200),
    ("GET", "/api/collections/two/items/12", {"Accept": "application/json"}, 200),
    ("GET", "/api/collections/one/items/latest", {}, 200),
    ("GET", "/api/collections/demo/summary", {}, 200),
    ("GET", "/api/collections/red%20fox/authors/Ada/books/11", {}, 200),
    ("GET", "/api/collections/one/items/bad", {"Accept": "text/plain"}, 404),
    ("GET", "/api/collections/one/other/42", {}, 404),
    ("GET", "/api/collections/one/items/42/extra", {}, 404),
    ("GET", "/api/collections/one", {}, 404),
    ("GET", "/api/injected/9", {}, 200),
    ("GET", "/api/injected/9000000000?page=4&lang=ja&extra=abc", {"X-Version": "7", "X-Tag": "book", "Cookie": "user=Sam"}, 200),
    ("GET", "/api/injected/10", {}, 200),
    ("GET", "/api/injected/bad", {}, 404),
    ("GET", "/api/injected/2?page=bad", {}, 404),
    ("GET", "/api/injected/3", {"X-Version": "bad"}, 400),
    ("POST", "/api/submit", form, 200, b"name=book&count=3"),
    ("POST", "/api/submit", form, 400, b"count=bad"),
    ("GET", "/api/books/bean/42", {}, 200),
    ("GET", "/api/books/bean/9876543210?page=3&q=red%20fox&tag=blue", {"Cookie": "user=Bob", "X-Version": "9000000000"}, 200),
    ("GET", "/api/books/bean/1?page=bad", {}, 404),
    ("GET", "/api/books/bean/bad", {}, 404),
    ("GET", "/api/books/bean/8", {"X-Version": "bad"}, 400),
    ("POST", "/api/books/bean/form?name=query", form, 200, b"name=first&count=7"),
    ("POST", "/api/books/bean/form", form, 200, b"name=second"),
    ("POST", "/api/books/bean/form", form, 400, b"count=bad"),
    ("GET", "/api/books/parent/123", {}, 200),
    ("GET", "/api/books/parent/bad", {}, 404),
    ("GET", "/api/books/current/edition", {}, 200),
    ("GET", "/api/books/previous/edition", {}, 404),
    ("GET", "/api/books/inherited/default", {}, 200),
    ("GET", "/api/books/inherited/default", {"X-Label": "blue"}, 200),
    ("GET", "/api/books/inherited/summary", {}, 200),
    ("GET", "/api/books/inherited/find", {}, 200),
    ("GET", "/api/books/inherited/find?code=abc", {}, 200),
    ("GET", "/api/books/lookup/42", {}, 200),
    ("GET", "/api/books/lookup/7?lang=ja", {}, 200),
    ("GET", "/api/books/lookup/bad", {}, 404),
    ("POST", "/api/books/inherited/publish", {"Content-Type": "text/plain", "X-Editor": "Ana"}, 200, b"title"),
    ("POST", "/api/books/inherited/publish", {"Content-Type": "application/json"}, 415, b"{}"),
    ("GET", "/api/books/new/location?key=now&old=then", {}, 200),
    ("GET", "/api/books/old/location", {}, 404),
    ("GET", "/api/books/hidden/location?replacement=test", {}, 404),
    ("GET", "/api/books/label/test", {}, 200),
    ("GET", "/api/books/label/invalid", {}, 404),
    ("GET", "/api/books/uuid/ABCDEF00-1234-4321-98AB-CDEF12345678", {}, 200),
    ("GET", "/api/books/uuid/invalid", {}, 404),
    ("GET", "/api/books/custom/alice", {}, 200),
    ("GET", "/api/books/custom/bob?shelf=A&cover=HARD&format=pdf", {"X-Edition":"7"}, 200),
    ("GET", "/api/books/custom/bob?cover=missing", {}, 404),
    ("GET", "/api/books/custom/bob?format=PRINT", {}, 404),
    ("GET", "/api/books/custom/invalid", {}, 200),
    ("GET", "/api/books/custom/bob", {"X-Edition":"invalid"}, 400),
    ("POST", "/api/books/mixed", {}, 200, b"empty"),
    ("POST", "/api/books/mixed?b=-128&s=32767&d=2.5&f=3.25", {"X-Flag": "true"}, 200, b"body"),
    ("POST", "/api/books/mixed?b=128", {}, 404, b"body"),
    ("POST", "/api/books/mixed?f=bad", {}, 404, b"body"),
    ("GET", "/api/books/numbers/90?small=+5", {}, 404),
    ("GET", "/api/books/decimal?letter=%E6%9D%B1", {}, 200),
    ("GET", "/api/books/decimal?opt=two", {}, 404),
    ("GET", "/api/books/numbers/12", {}, 200),
    ("GET", "/api/books/numbers/-9223372036854775808?page=-3&visible=TRUE&small=127", {"X-Count": "21", "X-Id": "9223372036854775807"}, 200),
    ("GET", "/api/books/numbers/90?visible=no&page=15", {}, 200),
    ("GET", "/api/books/numbers/bad", {}, 404),
    ("GET", "/api/books/numbers/90?small=128", {}, 404),
    ("GET", "/api/books/numbers/90?page=2147483648", {}, 404),
    ("GET", "/api/books/numbers/90", {"X-Count": "32768"}, 400),
    ("GET", "/api/books/numbers/90", {"X-Id": "not-a-number"}, 400),
    ("GET", "/api/books/decimal", {}, 200),
    ("GET", "/api/books/decimal?fraction=2.5&ratio=-1.25&limit=12&letter=A&opt=Z", {}, 200),
    ("GET", "/api/books/decimal?letter=xy", {}, 404),
    ("GET", "/api/books/decimal?ratio=bad", {}, 404),
    ("GET", "/api/books/format", {"Accept": "text/plain"}, 200),
    ("GET", "/api/books/format", {"Accept": "application/json"}, 200),
    ("GET", "/api/books/format", {"Accept": "text/plain;q=0.9,application/json;q=0.1"}, 200),
    ("GET", "/api/books/format", {"Accept": "application/json;q=1,text/plain;q=0.3"}, 200),
    ("GET", "/api/books/format", {"Accept": "image/png"}, 406),
    ("POST", "/api/books/convert", {"Content-Type": "text/plain", "Accept": "text/plain"}, 200, b"hello"),
    ("POST", "/api/books/convert", {"Content-Type": "text/html", "Accept": "text/plain"}, 200, b"hello"),
    ("POST", "/api/books/convert", {"Content-Type": "text/plain; charset=UTF-8", "Accept": "application/json"}, 200, b"hi"),
    ("POST", "/api/books/convert", {"Content-Type": "application/json", "Accept": "text/plain"}, 200, b'{"title":"story"}'),
    ("POST", "/api/books/convert", {"Content-Type": "application/json", "Accept": "application/json"}, 406, b"not JSON"),
    ("POST", "/api/books/convert", {"Content-Type": "application/pdf", "Accept": "image/png"}, 415, b"unsupported"),
    ("POST", "/api/books/convert", {"Content-Type": "text/html", "Accept": "application/json"}, 406, b"text"),
    ("GET", "/api/books/choice", {"Accept": "*/*;q=1, application/json;q=0.2"}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/*;q=1, application/json;q=0.2"}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/html;q=0, */*"}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/html;q=0.2, text/plain;q=0.9"}, 200),
    ("GET", "/api/books/weighted", {"Accept": "text/plain;q=1, application/json;q=0.8"}, 200),
    ("GET", "/api/books/choice", {}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/plain;q=0.1", "accept": "application/json"}, 200),
    ("GET", "/api/books/choice", {"Accept": "image/png"}, 406),
    ("GET", "/api/books/choice", {"Accept": "application/json"}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/plain;q=0.3, application/json;q=0.7"}, 200),
    ("GET", "/api/books/choice", {"Accept": "application/*"}, 200),
    ("GET", "/api/books/choice", {"Accept": "TEXT/HTML"}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/html;q=0, text/plain;q=0.5"}, 200),
    ("GET", "/api/books/choice", {"Accept": "application/json, text/plain"}, 200),
    ("GET", "/api/books/choice", {"Accept": "text/*, application/json"}, 200),
    ("GET", "/api/books/weighted", {"Accept": "*/*"}, 200),
    ("GET", "/api/books/weighted", {"Accept": "text/plain;q=1, application/json;q=0.2"}, 200),
    ("GET", "/api/books/wildcard", {"Accept": "text/csv"}, 200),
    ("GET", "/api/books/wildcard", {"Accept": "application/json"}, 406),
    ("GET", "/api/books", {"Accept": "application/json"}, 406),
    ("GET", "/api/books", {}, 200),
    ("GET", "/api/books?q=%E6%9D%B1%E4%BA%AC", {}, 200),
    ("GET", "/api/books/42", {}, 200),
    ("GET", "/api/books/42?page=3", {"X-Reader": "alice"}, 200),
    ("POST", "/api/books/42", {}, 200),
    ("DELETE", "/api/books/42", {}, 204),
    ("GET", "/api/books/missing", {}, 204),
    ("GET", "/api/books/42/extra", {}, 404),
    ("PUT", "/api/books", {}, 405),
    ("POST", "/api/books/echo", {}, 200, b""),
    ("POST", "/api/books/echo", {}, 200, "日本語🚀".encode()),
    ("PUT", "/api/books/42?mode=edit", {"Content-Type": "text/plain; charset=UTF-8"}, 200, "東京\r\n🚀".encode()),
    ("PUT", "/api/books/42?mode=edit", {"Content-Type": "text/custom; charset=ISO-8859-1"}, 200, b"caf\xe9"),
    ("PUT", "/api/books/42?mode=add", {"Content-Type": "Application/JSON"}, 200, b'{"id":42}'),
    ("PUT", "/api/books/42", {"Content-Type": "application/pdf"}, 415, b"bad"),
    ("POST", "/api/books/binary", {}, 200, bytes(range(256)) * 128),
    ("POST", "/api/books/binary", {"Content-Type": "application/octet-stream"}, 200, b"\x00\xfe\xff"),
    ("POST", "/api/books/binary", {"Content-Type": "text/plain"}, 415, b"x"),
    ("POST", "/api/books/json", {"Content-Type": "application/json"}, 200, '{"title":"東京","page":8}'.encode()),
    ("POST", "/api/books/array", {"Content-Type": "application/json"}, 200, b'[null,{"test":true}]'),
    ("POST", "/api/books/structure", {"Content-Type": "application/json"}, 200, b'{"items":[1,2,3]}'),
    ("POST", "/api/books/value", {"Content-Type": "application/json"}, 200, b'42'),
    ("GET", "/api/books/wildcard", {}, 406),
]


def probe(command, cases):
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 90
            while proc.poll() is None and time.monotonic() < deadline:
                match = re.search(rb"Serving HTTP on http://127.0.0.1:(\d+)/", os.pread(log.fileno(), log.tell(), 0))
                if match:
                    port = int(match[1])
                    break
                time.sleep(0.1)
            else:
                raise RuntimeError("REST server failed to start")
            results = []
            for method, path, headers, status, *entity in cases:
                conn = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
                try:
                    conn.request(method, path, body=entity[0] if entity else None, headers=headers)
                    response = conn.getresponse()
                    body = response.read()
                    if response.status != status:
                        raise AssertionError((method, path, status, response.status, body[:200]))
                    media = response.getheader("Content-Type", "").split(";")[0]
                    if path.startswith("/api/books/response/"):
                        books = [v for k, v in response.getheaders() if k.lower() == "x-book"]
                        results.append((media, body, books, response.getheader("Location")))
                    else:
                        results.append((media, body) if status == 200 else (status, body if status == 204 else None))
                finally:
                    conn.close()
            return results
        except Exception:
            print(os.pread(log.fileno(), log.tell(), 0).decode(errors="replace")[-3000:], file=sys.stderr)
            raise
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


resource = "example.Validated" if modules[0].startswith("--validation") else "example.Books"
validation = modules[:1] == ["--validation"]
if validation:
    modules = modules[1:]
    contract = []
    requests = [
        ("GET", "/api/check", {}, 400),
        ("GET", "/api/check?name=%20", {}, 400),
        ("GET", "/api/check?name=A&page=0", {}, 400),
        ("GET", "/api/check?name=B&page=10", {}, 400),
        ("GET", "/api/check?name=C", {"X-Code": "a"}, 400),
        ("GET", "/api/check/count", {}, 200),
        ("GET", "/api/check?name=Alice", {}, 200),
        ("GET", "/api/check?name=B&page=9", {"X-Code": "ok"}, 200),
        ("POST", "/api/check", {"Content-Type":"text/plain"}, 400, b"xy"),
        ("POST", "/api/check", {"Content-Type":"text/plain"}, 200, b"xyz"),
        ("GET", "/api/check/bad", {}, 500),
        ("GET", "/api/check/short", {}, 500),
        ("GET", "/api/check/range?from=5&to=2", {}, 400),
        ("GET", "/api/check/range?from=2&to=5", {}, 200),
        ("GET", "/api/check/limit?limit=0", {}, 400),
        ("GET", "/api/check/limit?limit=3", {}, 200),
        ("GET", "/api/check/filter", {}, 400),
        ("GET", "/api/check/filter?term=book&page=0", {}, 400),
        ("GET", "/api/check/filter?term=book", {}, 200),
        ("GET", "/api/check/key/x", {}, 400),
        ("GET", "/api/check/key/xy", {}, 200),
        ("GET", "/api/broken", {}, 400),
        ("GET", "/api/check/parent?q=%20", {}, 400),
        ("GET", "/api/check/parent?q=ok", {}, 200),
        ("GET", "/api/check/interface?q=x", {}, 400),
        ("GET", "/api/check/interface?q=ok", {}, 200),
        ("GET", "/api/check/generic-parent", {}, 400),
        ("GET", "/api/check/generic-parent?q=value", {}, 200),
        ("GET", "/api/check/generic", {}, 400),
        ("GET", "/api/check/generic?q=value", {}, 200),
        ("GET", "/api/check/parent-return", {}, 500),
        ("GET", "/api/parent-broken", {}, 400),
        ("GET", "/api/execution/class", {}, 200),
        ("GET", "/api/execution/all", {}, 400),
        ("GET", "/api/execution/implicit", {}, 500),
        ("GET", "/api/execution/getter", {}, 200),
        ("GET", "/api/execution/methods", {}, 400),
        ("GET", "/api/enabled/default", {}, 500),
        ("GET", "/api/enabled/none", {}, 200),
        ("GET", "/api/check/count", {}, 200),
    ]

if modules[:1] == ["--validation-mappers"]:
    resource = "example.ValidationMapped"
    modules = modules[1:]
    # An implementation may not redeclare the execution policy. The
    # mapper must see a ValidationException before the method runs.
    contract = [(("GET", "/api/mapped-errors/override?q=ok", {}, 200), b"ValidationException/2")]
    requests = [
        ("GET", "/api/mapped-errors", {}, 200),
        ("GET", "/api/mapped-bean", {}, 200),
        ("GET", "/api/mapped-errors?q=x", {}, 200),
        ("GET", "/api/mapped-errors?q=ok", {}, 200),
        ("GET", "/api/mapped-errors/invalid?n=1", {}, 200),
        ("GET", "/api/mapped-errors/fail", {}, 500),
        ("GET", "/api/mapped-errors/count", {}, 200),
    ]

if modules[:1] == ["--validation-fallback"]:
    resource = "example.ValidationFallback"
    modules = modules[1:]
    contract = []
    requests = [
        ("GET", "/api/validation-fallback", {}, 400),
        ("GET", "/api/validation-fallback?q=x", {}, 500),
        ("GET", "/api/validation-fallback?q=error", {}, 500),
        ("GET", "/api/validation-fallback?q=violation", {}, 400),
        ("GET", "/api/validation-fallback?q=other", {}, 200),
    ]

if modules[:1] == ["--validation-mapped"]:
    modules = modules[1:]
    contract = []
    requests = [
        ("GET", "/api/check/mapped", {}, 400),
        ("GET", "/api/check/mapped?q=x", {}, 500),
        ("GET", "/api/check/mapped?q=ok", {}, 200),
        ("GET", "/api/check/short", {}, 500),
        ("GET", "/api/broken", {}, 200),
        ("GET", "/api/check/count", {}, 200),
    ]

if modules[:1] in (["--validation-disabled"], ["--validation-none"]):
    disabled = modules[0] == "--validation-disabled"
    modules = modules[1:]
    contract = []
    requests = [
        ("GET", "/api/check/parent?q=%20", {}, 200),
        ("GET", "/api/check/short", {}, 200),
        ("GET", "/api/check/interface?q=x", {}, 200),
        ("GET", "/api/broken", {}, 400),
        ("GET", "/api/parent-broken", {}, 400),
        ("GET", "/api/execution/all", {}, 200 if disabled else 400),
        ("GET", "/api/execution/implicit", {}, 200 if disabled else 500),
        ("GET", "/api/enabled/default", {}, 200 if disabled else 500),
        ("GET", "/api/enabled/none", {}, 200),
    ]

if modules and modules[0] in ("--validation-hierarchy", "--validation-hierarchy-none", "--validation-hierarchy-disabled"):
    resource = "example.ValidationHierarchy"
    enabled = modules[0] != "--validation-hierarchy-disabled"
    defaults = modules[0] == "--validation-hierarchy"
    modules = modules[1:]
    requests = [
        ("GET", "/api/hierarchy/parent-off", {}, 200),
        ("GET", "/api/hierarchy/contract", {}, 400 if enabled else 200),
        ("GET", "/api/hierarchy/contract?q=ok", {}, 200),
        ("GET", "/api/hierarchy/overload", {}, 200),
    ]
    # Jakarta Validation 3.1 inherits the original declaration's mode.
    # Jersey 4.0.0 can apply the subclass's NONE instead, or report a
    # duplicate declaration for an annotation on the interface alone.
    contract = []
    for route, status in [
        ("parent", 400), ("parent?q=ok", 200), ("inherited", 500),
        ("contract-off", 200), ("generic", 400), ("generic?q=ok", 200),
        ("empty", 200), ("explicit", 400), ("forwarded", 500),
        ("defaults", 400 if defaults else 200), ("invalid?q=ok", 500),
    ]:
        status = status if enabled else 200
        contract.append((("GET", "/api/hierarchy/" + route, {}, status), b"ok" if status == 200 else None))

    contract.append((("GET", "/api/hierarchy/forwarded?q=valid", {}, 200), b"valid"))

explicit_types = ["MapperTypes$Stock", "MapperTypes$State"] if resource == "example.Books" else []
if classpath == "-" and resource == "example.ValidationHierarchy":
    # Run the hierarchy checks with just the two Jakarta API jars.
    expected = [("text/plain", b"ok") if status == 200 else (status, None)
                for _, _, _, status in requests]
else:
    expected = probe(["java", "-cp", classpath, "Reference", resource, *explicit_types], requests)
if resource == "example.ValidationMapped":
    assert [body for _, body in expected] == [
        b"parameter/1/0", b"bean/1/0", b"result/1/1", b"ok",
        b"UnexpectedTypeException/2", None, b"2",
    ], expected
if validation:
    # Rejected input never reaches the resource. Invalid return values
    # count as calls but must not escape into the response body.
    assert expected[5] == ("text/plain", b"0"), expected[5]
    assert expected[-1] == ("text/plain", b"11"), expected[-1]
cases = requests + [request for request, _ in contract]
for request, body in contract:
    status = request[3]
    media = "application/json" if request[1].endswith("/format") else "text/plain"
    expected.append((media, body) if status == 200 else (status, None))
for wasm in modules:
    actual = probe([cli, "run", "--listen", "127.0.0.1:0", wasm], cases)
    for request, want, got in zip(cases, expected, actual, strict=True):
        if want != got:
            raise AssertionError((request[:4], str(want)[:200], str(got)[:200]))
        print("PASS REST", os.path.basename(wasm), request[0], request[1], request[3])
