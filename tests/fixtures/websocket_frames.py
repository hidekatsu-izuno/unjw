"""Loopback WebSocket peer for the Java and Wasm frame comparison."""
import base64
import hashlib
import socket
import time
import ssl
import subprocess
import sys


def receive(stream, maximum=256):
    first, length = stream.read(2)
    if not length & 128:
        raise AssertionError("unmasked client frame")
    length &= 127
    if length == 126:
        length = int.from_bytes(stream.read(2), "big")
    elif length == 127:
        length = int.from_bytes(stream.read(8), "big")
    if length > maximum:
        raise AssertionError("unexpected client frame length")
    key = stream.read(4)
    data = stream.read(length)
    return first, bytes(b ^ key[i % 4] for i, b in enumerate(data))


def message(stream, opcode):
    data = bytearray()
    for _ in range(128):
        first, part = receive(stream, 32768)
        expect(first & 127, opcode)
        data.extend(part)
        if first & 128:
            return bytes(data)
        opcode = 0
    raise AssertionError("too many fragments")


def expect(actual, expected):
    if actual != expected:
        raise AssertionError((repr(actual)[:256], repr(expected)[:256]))


def exchange(sock, path, strict=False):
    sock.settimeout(10)
    with sock.makefile("rb") as stream:
        expected_path = path + b"?a=a%26b&a=c+d&k" if path == b"/jakarta" else path
        expect(stream.readline().split()[1], expected_path)
        headers = {}
        while True:
            line = stream.readline()
            if line == b"\r\n":
                break
            name, value = line.split(b":", 1)
            headers[name.lower()] = value.strip()
        key = headers[b"sec-websocket-key"] + b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
        accept = base64.b64encode(hashlib.sha1(key).digest())
        if path == b"/denied":
            expect(headers[b"x-probe"], b"configured")
            sock.sendall(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            return
        extra = b""
        if path == b"/configured":
            expect(headers[b"sec-websocket-protocol"], b"probe")
            expect(headers[b"x-probe"], b"configured")
            extra = b"X-Reply: one\r\nX-Reply: two\r\n"
        sock.sendall(b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\n"
                     b"Upgrade: websocket\r\nSec-WebSocket-Protocol: probe\r\n"
                     + extra + b"Sec-WebSocket-Accept: " + accept + b"\r\n\r\n")
        if path == b"/configured":
            expect(receive(stream)[0], 0x88)
            sock.sendall(b"\x88\x02\x03\xe8")
            return
        if path == b"/opening-failure":
            # No exception text or local-only 1006 on the wire.
            expect(receive(stream), (0x88, b"\x03\xe9"))
            return
        if path == b"/blocked":
            # Leave the frame unread until the client finishes both deadline checks.
            return
        if path == b"/live":
            for _ in range(4):
                expect(message(stream, 1), b"ok")
            expect(message(stream, 1), b"42")
            expect(receive(stream)[0], 0x88)
            sock.sendall(b"\x88\x02\x03\xe8")
            return
        if path == b"/idle":
            sock.settimeout(20)
            expect(receive(stream), (0x81, b"ready"))
            opcode, reply = receive(stream)
            expect((opcode, reply[:2]), (0x88, b"\x03\xe9"))
            sock.sendall(b"\x88\x02\x03\xe9")
            return
        if path in (b"/codecs", b"/codec-reply", b"/codec-streams"):
            if path == b"/codecs":
                expect(message(stream, 1), b"1:one")
                expect(message(stream, 1), b"2:two")
                expect(message(stream, 2), bytes([0, 255, 2]))
                expect(message(stream, 1), "aあ".encode())
                expect(message(stream, 2), bytes([12, 254]))
                expect(message(stream, 1), b"end")
            elif path == b"/codec-streams":
                expect(message(stream, 1), b"ready")
                sock.sendall(b"\x01\x01x\x80\x03" + "あ".encode())
                expect(message(stream, 1), "aあ".encode())
                sock.sendall(b"\x02\x01\xff\x80\x01\x01")
                expect(message(stream, 2), bytes([12, 254]))
            else:
                expect(message(stream, 1), b"ready")
                sock.sendall(b"\x81\x03hey")
                expect(message(stream, 1), b"1:parsed-hey")
                sock.sendall(b"\x82\x03\x00\xff\x02")
                expect(message(stream, 2), bytes([0, 255, 2]))
            sock.sendall(b"\x88\x02\x03\xe8")
            expect(receive(stream), (0x88, b"\x03\xe8"))
            return
        if path == b"/decoder-error":
            expect(receive(stream), (0x81, b"ready"))
            sock.sendall(b"\x81\x03bad\x81\x02ok")
            expect(message(stream, 1), b"parsed-ok")
            sock.sendall(b"\x88\x02\x03\xe8")
            expect(receive(stream), (0x88, b"\x03\xe8"))
            return
        if path == b"/switch":
            expect(receive(stream), (0x81, b"ready"))
            sock.sendall(b"\x02\x01\x01\x8a\x01*\x80\x01\x02\x82\x01\x03\x88\x02\x03\xe8")
            expect(receive(stream), (0x88, b"\x03\xe8"))
            return
        if path == b"/streams":
            expect(receive(stream), (0x81, b"ready"))
            sock.sendall(b"\x01\x02a\xe3\x80\x02\x81\x82")
            expect(message(stream, 1), "aあ".encode())
            sock.sendall(b"\x02\x01\xff\x80\x02\x00\x01")
            expect(message(stream, 2), b"\xff\x00\x01")
            for opcode in [1, 2]:
                sock.sendall(bytes([128 + opcode, 0]))
                expect(message(stream, opcode), b"")
            sock.sendall(b"\x88\x02\x03\xe8")
            expect(receive(stream), (0x88, b"\x03\xe8"))
            return
        if path in (b"/numbers", b"/flags"):
            expect(receive(stream), (0x81, b"ready"))
            cases = ([(b"2147483647", b"2147483648"), (b"-1", b"0")]
                     if path == b"/numbers" else [(b"TRUE", b"false"), (b"false", b"true")])
            for data, reply in cases:
                sock.sendall(bytes([0x81, len(data)]) + data)
                expect(message(stream, 1), reply)
            sock.sendall(b"\x88\x02\x03\xe8")
            expect(receive(stream), (0x88, b"\x03\xe8"))
            return
        if path == b"/byte-limit":
            expect(receive(stream), (0x81, b"ready"))
            a, b = "😀".encode(), "あ".encode()
            sock.sendall(bytes([1, 4]) + a + bytes([128, 3]) + b)
            expect(message(stream, 1), a + b)
            sock.sendall(bytes([1, 4]) + a + bytes([128, 4]) + b + b"x")
            opcode, reply = receive(stream)
            expect((opcode, reply[:2]), (0x88, b"\x03\xf1"))
            sock.sendall(b"\x88\x02\x03\xf1")
            return
        if path == b"/annotated":
            expect(receive(stream), (0x81, b"ready"))
            sock.sendall(b"\x8a\x01*\x81\x03abc")
            expect(receive(stream), (0x81, b"abc!"))
            sock.sendall(b"\x02\x01\xff\x80\x01\x07\x88\x02\x03\xe8")
            expect(receive(stream), (0x88, b"\x03\xe8"))
            return
        if path in (b"/text-limit", b"/binary-limit"):
            expect(receive(stream), (0x81, b"ready"))
            first = 1 if path == b"/text-limit" else 2
            sock.sendall(bytes([first, 2]) + b"ab\x80\x01c")
            opcode, reply = receive(stream)
            expect((opcode, reply[:2]), (0x88, b"\x03\xf1"))
            sock.sendall(b"\x88\x02\x03\xf1")
            return
        if path == b"/jakarta":
            expect(headers[b"sec-websocket-protocol"].replace(b" ", b""), b"first,probe")
            expect(receive(stream), (0x81, b"hello"))
            expect(receive(stream), (0x81, b"42"))
            expect(receive(stream), (0x82, b"\x03\x04"))
            expect(receive(stream), (0x81, b"async"))
            expect(receive(stream), (0x82, b"\x01\x02"))
            expect(message(stream, 2), b"")
            expect(message(stream, 1), b"")
            expect(message(stream, 2), bytes([255, 1, 2]) + bytes(9000))
            expect(message(stream, 1).decode(), "start" + "x" * 8191 + "😀終")
            expect(message(stream, 1), b"batch1")
            expect(message(stream, 1), b"batch2")
            expect(message(stream, 2), bytes(9000))
            expect(message(stream, 1), b"batch3")
            expect(message(stream, 1), b"after")
            sock.sendall(b"\x8a\x01*")
            sock.sendall(b"\x01\x02a\xe3\x80\x03\x81\x82b\x81\x01c"
                         b"\x02\x02\x00\xff\x80\x01\x07\x82\x01\x09"
                         b"\x88\x06\x03\xe8done")
            opcode, reply = receive(stream)
            expect((opcode, reply[:2]), (0x88, b"\x03\xe8"))
            return
        if path == b"/client":
            expect(receive(stream), (0x88, b"\x03\xe8bye"))
            sock.sendall(b"\x88\x05\x03\xe8bye")
            return
        if path in (b"/invalid", b"/utf8"):
            # Either a continuation without a message or a truncated UTF-8 sequence.
            if path == b"/invalid":
                sock.sendall(b"\x80\x00")
                expected = 1002
            else:
                sock.sendall(b"\x01\x02a\xe3\x80\x01\x81")
                expected = 1007
            # OpenJDK can close the transport before its asynchronous
            # protocol reply reaches us. Require the reply on unjw TLS.
            if not isinstance(sock, ssl.SSLSocket):
                expect(stream.read(1), b"")
            elif strict or stream.peek(1):
                expect(receive(stream), (0x88, expected.to_bytes(2, "big")))
            return
        if path == b"/frames":
            expect(receive(stream), (1, b"abc"))
            expect(receive(stream), (128, "日本".encode()))
            expect(receive(stream), (2, bytes([10, 11])))
            expect(receive(stream), (128, bytes([13])))
            expect(receive(stream), (0x82, bytes(range(256))))
            expect(receive(stream), (0x89, b"*"))
            # Split one UTF-8 code point across a ping and two data frames.
            sock.sendall(b"\x8a\x01*\x01\x02a\xe3\x89\x01!\x80\x03\x81\x82b"
                         b"\x02\x02\x00\xff\x80\x01\x07")
            expect(receive(stream), (0x8a, b"!"))
            sock.sendall(b"\x88\x00")
            expected = b"\x03\xe8"
        else:
            sock.sendall(b"\x88\x06\x0b\xb9done")
            expected = b"\x0b\xb9"
        reply = receive(stream)
        expect(reply, (0x88, expected))


def serve(server, context, mode, client):
    if mode == "--jakarta-configurator":
        conn, _ = server.accept()
        with conn:
            exchange(conn, b"/denied")
        for _ in range(3):
            conn, _ = server.accept()
            with conn:
                exchange(conn, b"/configured")
        return
    if mode == "--jakarta-opening":
        conn, _ = server.accept()
        with conn:
            exchange(conn, b"/opening-failure")
        return
    if mode == "--jakarta-terminal":
        for path in [b"/invalid", b"/utf8"]:
            conn, _ = server.accept()
            with conn:
                exchange(conn, path)
        return
    if mode == "--jakarta-deadline":
        from contextlib import ExitStack
        with ExitStack() as sockets:
            server.settimeout(90)
            for path in (b"/blocked", b"/blocked", b"/live"):
                conn = sockets.enter_context(server.accept()[0])
                exchange(conn, path)
        return
    if mode in ("--jakarta", "--jakarta-codecs"):
        if mode == "--jakarta-codecs":
            paths = [b"/codecs", b"/codec-reply", b"/codec-streams"]
            if client.args[-1] == "unjw":
                paths.extend([b"/decoder-error", b"/decoder-error"])
        else:
            paths = [b"/jakarta", b"/text-limit", b"/binary-limit", b"/annotated", b"/annotated"]
            if client.args[-1] == "unjw":
                paths.extend([b"/switch", b"/byte-limit"])
            paths.extend([b"/numbers", b"/flags", b"/streams", b"/streams", b"/idle"])
        for path in paths:
            deadline = time.monotonic() + 90
            server.settimeout(0.5)
            while True:
                try:
                    conn, _ = server.accept()
                    break
                except TimeoutError:
                    if client.poll() is not None or time.monotonic() >= deadline:
                        raise AssertionError(f"missing WebSocket connection for {path!r}")
            with conn:
                exchange(conn, path)
        return
    if mode == "--jakarta-tls":
        conn, _ = server.accept()
        with conn:
            conn.settimeout(10)
            with context.wrap_socket(conn, server_side=True) as secure:
                exchange(secure, b"/client")
    if mode in ("--untrusted", "--jakarta-tls"):
        conn, _ = server.accept()
        with conn:
            conn.settimeout(10)
            try:
                with context.wrap_socket(conn, server_side=True):
                    raise AssertionError("untrusted certificate accepted")
            except ssl.SSLError:
                return
    for endpoint in [b"/frames", b"/failed", b"/invalid", b"/utf8", b"/client"]:
        conn, _ = server.accept()
        with conn:
            conn.settimeout(10)
            if context:
                with context.wrap_socket(conn, server_side=True) as secure:
                    exchange(secure, endpoint, mode == "--tls-strict")
            else:
                exchange(conn, endpoint)


if __name__ == "__main__":
    command = sys.argv[1:]
    context = None
    mode = command[0]
    if mode in ("--tls", "--tls-strict", "--untrusted", "--jakarta-tls"):
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(command[1], command[2])
        command = command[3:]
    with socket.socket() as server:
        server.bind(("127.0.0.1", 0))
        if mode == "--jakarta-deadline":
            server.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 4096)
        server.listen()
        if mode in ("--jakarta", "--jakarta-codecs", "--jakarta-tls", "--jakarta-deadline", "--jakarta-terminal", "--jakarta-opening", "--jakarta-configurator"):
            if mode != "--jakarta-tls":
                command = command[1:]
            command = [arg.replace("{port}", str(server.getsockname()[1])) for arg in command]
        server.settimeout(12)
        command.append(str(server.getsockname()[1]))
        if mode in ("--jakarta", "--jakarta-codecs", "--jakarta-configurator") and "--allow-outgoing" in command:
            command.append("unjw")
        if context:
            command.append(mode)
        with subprocess.Popen(command) as client:
            try:
                serve(server, context, mode, client)
                sys.exit(client.wait(timeout=10))
            finally:
                if client.poll() is None:
                    client.kill()
