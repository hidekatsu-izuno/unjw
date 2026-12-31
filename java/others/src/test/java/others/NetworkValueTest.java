// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class NetworkValueTest {
    @Test void cookieHandlerRestrictsPathAndSecureTransport() throws Exception {
        CookieHandler handler = new CookieManager(null, CookiePolicy.ACCEPT_ORIGINAL_SERVER);
        URI origin = URI.create("https://example.invalid/orders/index");
        handler.put(origin, Map.of("Set-Cookie", List.of("theme=dark; Path=/orders; Secure")));
        assertEquals(List.of("theme=dark"), handler.get(origin, Map.of()).get("Cookie"));
        for (var uri : List.of(origin.resolve("/other"), URI.create("http://example.invalid/orders/"))) {
            assertTrue(handler.get(uri, Map.of()).get("Cookie").isEmpty());
        }
        handler.put(origin, Map.of("Set-Cookie", List.of("theme=gone; Path=/orders; Max-Age=0; Secure")));
        assertTrue(handler.get(origin, Map.of()).get("Cookie").isEmpty());
    }

    @Test void versionZeroAndOneCookiesSerializePathDifferently() {
        var cookie = new HttpCookie("theme", "blue");
        cookie.setCommentURL("https://example.invalid/about");
        cookie.setDiscard(true);
        cookie.setPath("/orders");
        assertTrue(cookie.getDiscard());
        assertEquals("https://example.invalid/about", cookie.getCommentURL());
        assertEquals("theme=\"blue\";$Path=\"/orders\"", cookie.toString());
        cookie.setVersion(0);
        assertEquals("theme=blue", cookie.toString());
    }

    @Test void formEncodingDistinguishesLiteralPlusFromSpace() {
        String encoded = URLEncoder.encode("本+ a/b", StandardCharsets.UTF_8);
        assertEquals("%E6%9C%AC%2B+a%2Fb", encoded);
        assertEquals("本+ a/b", URLDecoder.decode(encoded, StandardCharsets.UTF_8));
        assertThrows(IllegalArgumentException.class, () -> URLDecoder.decode("abc%2", StandardCharsets.UTF_8));
    }

    @Test void addressEqualityUsesBytesWithoutResolvingHostnames() throws Exception {
        var one = (Inet4Address) InetAddress.getByAddress("one.invalid", new byte[]{127, 0, 0, 1});
        var two = (Inet4Address) InetAddress.getByAddress("two.invalid", new byte[]{127, 0, 0, 1});
        assertEquals(one, two);
        assertEquals(one.hashCode(), two.hashCode());
        var first = Inet6Address.getByAddress("one.invalid", new byte[16], 0);
        var second = Inet6Address.getByAddress("two.invalid", new byte[16], 0);
        assertEquals(first, second);
        assertEquals(first.hashCode(), second.hashCode());
        var remote = InetSocketAddress.createUnresolved("host.invalid", 8080);
        assertTrue(remote.toString().contains("host.invalid"));
        assertTrue(new Proxy(Proxy.Type.HTTP, remote).toString().contains("8080"));
        var path = Path.of("local.sock");
        assertEquals(path.toString(), UnixDomainSocketAddress.of(path).toString());
        ProtocolFamily family = StandardProtocolFamily.UNIX;
        assertEquals("UNIX", family.name());
    }

    @Test void permissionCollectionCombinesActionsWithinThePortRange() {
        var range = new SocketPermission("127.0.0.1:8000-8010", "connect");
        var equivalent = new SocketPermission("127.0.0.1:8000-8010", "resolve,connect");
        assertTrue(range.equals(equivalent));
        assertEquals(range.hashCode(), equivalent.hashCode());
        assertEquals("connect,resolve", range.getActions());
        assertTrue(range.implies(new SocketPermission("127.0.0.1:8000", "connect")));
        assertFalse(range.implies(new SocketPermission("127.0.0.1:8011", "connect")));
        var group = range.newPermissionCollection();
        group.add(range);
        group.add(new SocketPermission("127.0.0.1:8001", "accept"));
        assertTrue(group.implies(new SocketPermission("127.0.0.1:8001", "connect,accept")));
        assertFalse(group.implies(new SocketPermission("127.0.0.1:8002", "connect,accept")));
    }
}
