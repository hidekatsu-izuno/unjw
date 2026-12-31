// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.websocket.*;
import jakarta.websocket.server.*;
import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;
import org.glassfish.tyrus.core.RequestContext;
import org.glassfish.tyrus.core.TyrusUpgradeResponse;
import org.glassfish.tyrus.server.TyrusServerContainer;
import org.glassfish.tyrus.spi.WebSocketEngine;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

public class SocketDeploymentTest {
    @ServerEndpoint("/updates")
    public static class Updates {
        @OnMessage public String echo(String message) { return message; }
    }

    public static class Configured extends Endpoint {
        public Configured() { super(); }
        public void onOpen(Session session, EndpointConfig config) {
            session.getUserProperties().put("opened", true);
        }
    }

    static class Registry extends TyrusServerContainer {
        final List<Class<?>> annotated = new ArrayList<>();
        final List<ServerEndpointConfig> configured = new ArrayList<>();
        Registry() { super(new HashSet<Class<?>>()); }
        public Map<String, Object> getProperties() { return Map.of(); }
        public void register(Class<?> endpoint) { annotated.add(endpoint); }
        public void register(ServerEndpointConfig endpoint) { configured.add(endpoint); }
        public WebSocketEngine getWebSocketEngine() { throw new UnsupportedOperationException(); }
    }

    public static class LocalProvider extends ContainerProvider {
        public LocalProvider() { super(); }
        protected WebSocketContainer getContainer() {
            InvocationEvidence.callback();
            return new Registry();
        }
    }

    @Test void serviceDiscoveryChoosesAnIndependentContainerForEachApplication(@TempDir Path dir) throws Exception {
        String resource = "META-INF/services/" + ContainerProvider.class.getName();
        Files.createDirectories(dir.resolve(resource).getParent());
        Files.writeString(dir.resolve(resource), LocalProvider.class.getName());
        Thread thread = Thread.currentThread();
        var previous = thread.getContextClassLoader();
        try (var loader = new URLClassLoader(new URL[]{dir.toUri().toURL()}, previous) {
            public Enumeration<URL> getResources(String name) throws IOException {
                return resource.equals(name) ? findResources(name) : super.getResources(name);
            }
        }) {
            thread.setContextClassLoader(loader);
            var first = assertInstanceOf(Registry.class, ContainerProvider.getWebSocketContainer());
            var second = assertInstanceOf(Registry.class, ContainerProvider.getWebSocketContainer());
            try {
                second.setDefaultMaxTextMessageBufferSize(1024);
                first.setDefaultMaxTextMessageBufferSize(8192);
                assertEquals(1024, second.getDefaultMaxTextMessageBufferSize());
                assertEquals(8192, first.getDefaultMaxTextMessageBufferSize());
            } finally {
                first.stop();
                second.stop();
            }
        } finally {
            thread.setContextClassLoader(previous);
        }
    }

    @Test void deploymentRegistersBothEndpointFormsAndRejectsUpgradeWithoutServletSupport() throws Exception {
        var registry = new Registry();
        ServerContainer container = registry;
        var config = ServerEndpointConfig.Builder.create(Configured.class, "/manual").build();
        ServerApplicationConfig selection = new ServerApplicationConfig() {
            public Set<Class<?>> getAnnotatedEndpointClasses(Set<Class<?>> scanned) {
                return scanned.contains(Updates.class) ? Set.of(Updates.class) : Set.of();
            }
            public Set<ServerEndpointConfig> getEndpointConfigs(Set<Class<? extends Endpoint>> scanned) {
                return scanned.contains(Configured.class) ? Set.of(config) : Set.of();
            }
        };
        try {
            for (var endpoint : selection.getAnnotatedEndpointClasses(Set.of(Updates.class, String.class)))
                container.addEndpoint(endpoint);
            for (var endpoint : selection.getEndpointConfigs(Set.of(Configured.class)))
                container.addEndpoint(endpoint);
            assertTrue(registry.annotated.isEmpty());
            assertTrue(registry.configured.isEmpty());
            registry.start("/", 0);
            assertEquals(List.of(Updates.class), registry.annotated);
            assertEquals(List.of(config), registry.configured);
            assertThrows(UnsupportedOperationException.class,
                    () -> container.upgradeHttpToWebSocket(new Object(), new Object(), config, Map.of()));
        } finally {
            registry.stop();
        }
    }

    @Test void defaultHandshakePreservesExistingHeadersAndCreatesFreshEndpoints() throws Exception {
        var configurator = new ServerEndpointConfig.Configurator().getContainerDefaultConfigurator();
        var config = ServerEndpointConfig.Builder.create(Configured.class, "/manual").configurator(configurator).build();
        var request = RequestContext.Builder.create().requestURI(URI.create("ws://example.invalid/manual")).build();
        HandshakeResponse response = new TyrusUpgradeResponse();
        response.getHeaders().put("X-Trace", List.of("test"));
        configurator.modifyHandshake(config, request, response);
        assertEquals(List.of("test"), response.getHeaders().get("X-Trace"));
        assertNotSame(configurator.getEndpointInstance(Configured.class), configurator.getEndpointInstance(Configured.class));
        assertEquals("chat", configurator.getNegotiatedSubprotocol(List.of("chat"), List.of("other", "chat")));
    }

    @Test void streamCodecsPreserveLongMultilingualMessagesAndRejectTruncatedFrames() throws Exception {
        Encoder.TextStream<String> textEncoder = (s, out) -> out.write(s);
        Decoder.TextStream<String> textDecoder = reader -> {
            var out = new StringWriter();
            reader.transferTo(out);
            return out.toString();
        };
        String text = "更新😀".repeat(4096);
        var chars = new StringWriter();
        textEncoder.encode(text, chars);
        assertEquals(text, textDecoder.decode(new StringReader(chars.toString())));
        Encoder.BinaryStream<String> binaryEncoder = (s, out) -> new DataOutputStream(out).writeUTF(s);
        Decoder.BinaryStream<String> binaryDecoder = in -> new DataInputStream(in).readUTF();
        var bytes = new ByteArrayOutputStream();
        binaryEncoder.encode(text, bytes);
        byte[] payload = bytes.toByteArray();
        assertEquals(text, binaryDecoder.decode(new ByteArrayInputStream(payload)));
        assertThrows(EOFException.class, () -> binaryDecoder.decode(new ByteArrayInputStream(payload, 0, payload.length - 1)));
    }
}
