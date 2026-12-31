// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.websocket.*;
import jakarta.websocket.server.HandshakeRequest;
import java.net.URI;
import java.nio.ByteBuffer;
import java.security.Principal;
import java.util.*;
import org.glassfish.tyrus.core.RequestContext;
import org.glassfish.tyrus.core.TyrusExtension;
import org.glassfish.tyrus.core.TyrusUpgradeResponse;
import org.glassfish.tyrus.core.coder.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SocketCodecTest {
    @Test
    void textAndBinaryCodersPreservePayloads() throws Exception {
        ClientEndpointConfig config = ClientEndpointConfig.Builder.create().build();
        Encoder.Text<String> textOut = new NoOpTextCoder();
        Decoder.Text<String> textIn = new NoOpTextCoder();
        textOut.init(config);
        textIn.init(config);
        try {
            String payload = textOut.encode("sample Ω");
            assertTrue(textIn.willDecode(payload));
            assertEquals("sample Ω", textIn.decode(payload));
        } finally {
            textOut.destroy();
            textIn.destroy();
        }
        Encoder.Binary<byte[]> binaryOut = new NoOpByteArrayCoder();
        Decoder.Binary<byte[]> binaryIn = new NoOpByteArrayCoder();
        byte[] bytes = {1, 0, -1};
        ByteBuffer encoded = binaryOut.encode(bytes);
        assertTrue(binaryIn.willDecode(encoded));
        assertArrayEquals(bytes, binaryIn.decode(encoded));
    }

    @Test
    void handshakeExposesParametersPrincipalAndRoleDecisions() {
        Object session = new Object();
        Principal user = () -> "reader";
        URI uri = URI.create("wss://example.org/channel");
        HandshakeRequest request = RequestContext.Builder.create()
                .requestURI(uri).queryString("tag=a&tag=b")
                .parameterMap(Map.of("tag", new String[]{"a", "b"}))
                .httpSession(session).userPrincipal(user).isUserInRoleDelegate("reader"::equals).build();
        assertEquals(uri, request.getRequestURI());
        assertEquals("tag=a&tag=b", request.getQueryString());
        assertEquals(List.of("a", "b"), request.getParameterMap().get("tag"));
        assertSame(session, request.getHttpSession());
        assertSame(user, request.getUserPrincipal());
        assertTrue(request.isUserInRole("reader"));
        assertFalse(request.isUserInRole("writer"));
        assertTrue(request.getHeaders().isEmpty());
        HandshakeResponse response = new TyrusUpgradeResponse();
        var customizer = new ClientEndpointConfig.Configurator();
        Map<String, List<String>> headers = new HashMap<>();
        headers.put("X-Test", List.of("one"));
        customizer.beforeRequest(headers);
        assertEquals(List.of("one"), headers.get("X-Test"));
        response.getHeaders().putAll(headers);
        customizer.afterResponse(response);
        assertEquals(List.of("one"), response.getHeaders().get("X-Test"));
    }

    @Test
    void parsedExtensionsPreserveParameters() {
        var extensions = TyrusExtension.fromString(List.of("sample; mode=fast"));
        assertEquals(1, extensions.size());
        Extension extension = extensions.getFirst();
        assertEquals("sample", extension.getName());
        Extension.Parameter mode = extension.getParameters().getFirst();
        assertEquals("mode", mode.getName());
        assertEquals("fast", mode.getValue());
    }

    @Test
    void sendResultsSeparateSuccessAndFailureWithoutAnActiveSession() {
        SendResult ok = new SendResult();
        assertTrue(ok.isOK());
        assertNull(ok.getSession());
        assertNull(ok.getException());
        Throwable cause = new IllegalStateException("closed");
        SendResult failed = new SendResult(cause);
        assertFalse(failed.isOK());
        assertSame(cause, failed.getException());
        assertTrue(new CloseReason(CloseReason.CloseCodes.NORMAL_CLOSURE, "done").toString().contains("done"));
    }
}
