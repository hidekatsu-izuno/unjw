// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.InetAddress;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.security.KeyStore;
import javax.net.ssl.*;

// A one-shot loopback peer for runtimes with a single guest execution thread.
public final class CertificatePeer {
    public static void main(String[] args) throws Exception {
        Path dir = Path.of(args[0]);
        String mode = args[1];
        char[] password = CertificateLifecycleTest.PASSWORD.toCharArray();
        var store = KeyStore.getInstance(dir.resolve("test.p12").toFile(), password);
        var keys = KeyManagerFactory.getInstance("SunX509");
        keys.init(store, password);
        var tls = SSLContext.getInstance("TLS");
        tls.init(keys.getKeyManagers(), null, null);
        try (var listener = tls.getServerSocketFactory().createServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))) {
            listener.setSoTimeout(30000);
            Files.writeString(dir.resolve(mode + ".port"), Integer.toString(listener.getLocalPort()) + "\n");
            try (var peer = (SSLSocket) listener.accept()) {
                peer.setSoTimeout(5000);
                var in = peer.getInputStream();
                var out = peer.getOutputStream();
                if (mode.equals("https")) {
                    var lines = new BufferedReader(new InputStreamReader(in, StandardCharsets.US_ASCII));
                    if (!"GET /health HTTP/1.1".equals(lines.readLine())) throw new IOException("Unexpected request");
                    while (!java.util.Objects.requireNonNull(lines.readLine()).isEmpty()) {
                        // Consume request headers.
                    }
                    out.write(("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK")
                            .getBytes(StandardCharsets.US_ASCII));
                } else {
                    out.write(in.read() + 1);
                }
                out.flush();
                Files.writeString(dir.resolve(mode + ".protocol"), peer.getSession().getProtocol());
            }
        }
    }
}
