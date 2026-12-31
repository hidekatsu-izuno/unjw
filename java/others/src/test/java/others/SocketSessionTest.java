// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.websocket.*;
import java.nio.ByteBuffer;
import java.util.*;
import java.util.concurrent.*;
import org.glassfish.tyrus.client.ClientManager;
import org.glassfish.tyrus.core.*;
import org.glassfish.tyrus.core.frame.*;
import org.glassfish.tyrus.spi.CompletionHandler;
import org.junit.jupiter.api.*;
import static org.junit.jupiter.api.Assertions.*;

class SocketSessionTest {
    private final ClientManager container = ClientManager.createClient();
    private final List<byte[]> frames = new CopyOnWriteArrayList<>();
    private final List<String> received = new ArrayList<>();
    private Session session;
    private TyrusWebSocket socket;
    private CloseReason closed;
    private Throwable failure;

    private final Endpoint endpoint = new Endpoint() {
        public void onOpen(Session opened, EndpointConfig config) {
            MessageHandler.Whole<String> sink = received::add;
            opened.addMessageHandler(String.class, (MessageHandler.Whole<String>) text -> {
                if (text.isEmpty()) throw new IllegalArgumentException("empty message");
                sink.onMessage(text);
            });
        }
        public void onClose(Session session, CloseReason reason) {
            super.onClose(session, reason);
            closed = reason;
        }
        public void onError(Session session, Throwable error) {
            super.onError(session, error);
            failure = error;
        }
    };

    @BeforeEach void open() throws Exception {
        container.setDefaultMaxTextMessageBufferSize(512);
        container.setDefaultMaxBinaryMessageBufferSize(256);
        var config = ClientEndpointConfig.Builder.create().build();
        var wrapper = new TyrusEndpointWrapper(endpoint, config, ComponentProviderService.createClient(),
                container, "ws://localhost/local", null, new TyrusEndpointWrapper.SessionListener() {},
                null, org.glassfish.tyrus.core.monitoring.EndpointEventListener.NO_OP, false);
        var protocol = Version.DRAFT17.createHandler(false, null);
        socket = new TyrusWebSocket(protocol, wrapper);
        protocol.setWebSocket(socket);
        // Collect complete frames in memory. No network client is connected.
        protocol.setWriter(new org.glassfish.tyrus.spi.Writer() {
            public void write(ByteBuffer data, CompletionHandler<ByteBuffer> completion) {
                byte[] bytes = new byte[data.remaining()];
                data.get(bytes);
                frames.add(bytes);
                if (completion != null) completion.completed(data);
            }
            public void close() {}
        });
        var debug = new DebugContext();
        session = wrapper.createSessionForRemoteEndpoint(socket, "chat", List.of(), debug);
        var request = RequestContext.Builder.create().requestURI(java.net.URI.create("ws://localhost/local")).build();
        socket.onConnect(request, "chat", List.of(), null, debug);
        assertNull(failure);
    }

    @AfterEach void stop() throws Exception {
        try {
            if (session != null && session.isOpen()) session.close();
        } finally {
            container.shutdown();
        }
    }

    @Test void textDeliveryAndClosureReachEndpoint() {
        assertEquals(512, session.getMaxTextMessageBufferSize());
        assertEquals(256, session.getMaxBinaryMessageBufferSize());
        assertEquals("13", session.getProtocolVersion());
        assertTrue(session.getNegotiatedExtensions().isEmpty());
        assertTrue(session.getPathParameters().isEmpty());
        assertNull(session.getUserPrincipal());
        socket.onMessage(new TextFrame("hello", true, false));
        assertNull(failure);
        assertEquals(List.of("hello"), received);
        socket.onClose(new CloseFrame(new CloseReason(CloseReason.CloseCodes.NORMAL_CLOSURE, "done")));
        assertEquals("done", closed.getReasonPhrase());
        assertFalse(session.isOpen());
    }

    @Test void basicSenderDistinguishesInitialAndContinuationFrames() throws Exception {
        RemoteEndpoint.Basic basic = session.getBasicRemote();
        basic.sendText("a", false);
        basic.sendText("b", true);
        basic.sendBinary(ByteBuffer.wrap(new byte[]{3}), false);
        basic.sendBinary(ByteBuffer.wrap(new byte[]{4}), true);
        assertEquals(4, frames.size());
        assertArrayEquals(new byte[]{1, 1, 'a'}, frames.get(0));
        assertArrayEquals(new byte[]{(byte) 128, 1, 'b'}, frames.get(1));
        assertArrayEquals(new byte[]{2, 1, 3}, frames.get(2));
        assertArrayEquals(new byte[]{(byte) 128, 1, 4}, frames.get(3));
    }

    @Test void controlPayloadsAreBoundedAndPreserved() throws Exception {
        RemoteEndpoint remote = session.getBasicRemote();
        remote.sendPing(ByteBuffer.wrap(new byte[]{9}));
        remote.sendPong(ByteBuffer.wrap(new byte[]{7}));
        assertArrayEquals(new byte[]{(byte) 137, 1, 9}, frames.get(0));
        assertArrayEquals(new byte[]{(byte) 138, 1, 7}, frames.get(1));
        assertThrows(IllegalArgumentException.class, () -> remote.sendPing(ByteBuffer.allocate(126)));
        assertEquals(2, frames.size());
    }

    @Test void asynchronousCompletionReportsActualWriterResult() throws Exception {
        RemoteEndpoint.Async remote = session.getAsyncRemote();
        remote.setSendTimeout(2000);
        assertEquals(2000, remote.getSendTimeout());
        var delivered = new CompletableFuture<SendResult>();
        SendHandler completion = delivered::complete;
        remote.sendText("ok", result -> {
            if (result.isOK()) completion.onResult(result);
            else delivered.completeExceptionally(result.getException());
        });
        assertTrue(delivered.get(5, TimeUnit.SECONDS).isOK());
        remote.sendBinary(ByteBuffer.wrap(new byte[]{5})).get(5, TimeUnit.SECONDS);
        assertArrayEquals(new byte[]{(byte) 129, 2, 'o', 'k'}, frames.get(0));
        assertArrayEquals(new byte[]{(byte) 130, 1, 5}, frames.get(1));
    }

    @Test void wholeHandlerReceivesOneReassembledMessage() {
        socket.onFragment(new TextFrame("one", false, false), false);
        assertTrue(received.isEmpty());
        socket.onFragment(new TextFrame("two", true, true), true);
        assertNull(failure);
        assertEquals(List.of("onetwo"), received);
    }

    @Test void replacingHandlerDeliversEachFragmentWithItsFinalFlag() {
        MessageHandler whole = InvocationEvidence.observed(MessageHandler.class, session.getMessageHandlers().iterator().next());
        assertInstanceOf(MessageHandler.Whole.class, whole);
        session.removeMessageHandler(whole);
        var parts = new ArrayList<String>();
        MessageHandler.Partial<String> sink = (text, last) -> parts.add(text + ":" + last);
        var index = new java.util.concurrent.atomic.AtomicInteger();
        session.addMessageHandler(String.class, (MessageHandler.Partial<String>)
                (text, last) -> sink.onMessage(index.incrementAndGet() + ":" + text, last));
        socket.onFragment(new TextFrame("one", false, false), false);
        socket.onFragment(new TextFrame("two", true, true), true);
        assertNull(failure);
        assertEquals(List.of("1:one:false", "2:two:true"), parts);
        assertTrue(received.isEmpty());
    }

    @Test void rejectedMessageIdentifiesSessionAndDoesNotReachSink() {
        socket.onMessage(new TextFrame("", true, false));
        assertTrue(received.isEmpty());
        var error = assertInstanceOf(IllegalArgumentException.class, failure);
        assertEquals("empty message", error.getMessage());
        var report = new SessionException("delivery failed", error, session);
        assertSame(error, report.getCause());
        assertSame(session, report.getSession());
    }

    @Test void openingOnAnExistingHandlerFailsWithoutReplacingIt() {
        var handlers = Set.copyOf(session.getMessageHandlers());
        assertThrows(IllegalStateException.class,
                () -> endpoint.onOpen(session, ClientEndpointConfig.Builder.create().build()));
        assertEquals(handlers, session.getMessageHandlers());
        socket.onMessage(new TextFrame("original", true, false));
        assertEquals(List.of("original"), received);
    }

    @ClientEndpoint
    public static class Lifecycle {
        final List<String> events = new ArrayList<>();
        @OnOpen public void connected(Session session) { events.add("open:" + session.getId()); }
        @OnError public void failed(Throwable exception) { events.add("error:" + exception.getMessage()); }
        @OnClose public void finished(CloseReason reason) { events.add("close:" + reason.getReasonPhrase()); }
    }

    @Test void annotatedClientRoutesLifecycleArgumentsToTheConfiguredInstance() throws Exception {
        var target = new Lifecycle();
        var errors = new ErrorCollector();
        var client = AnnotatedEndpoint.fromInstance(target, ComponentProviderService.createClient(), false,
                512, errors, Set.of());
        assertTrue(errors.isEmpty());
        InvocationEvidence.observed(OnOpen.class,
                Lifecycle.class.getMethod("connected", Session.class).getAnnotation(OnOpen.class));
        InvocationEvidence.observed(OnError.class,
                Lifecycle.class.getMethod("failed", Throwable.class).getAnnotation(OnError.class));
        InvocationEvidence.observed(OnClose.class,
                Lifecycle.class.getMethod("finished", CloseReason.class).getAnnotation(OnClose.class));
        client.onOpen(session, client.getEndpointConfig());
        client.onError(session, new IllegalArgumentException("wrong format"));
        client.onClose(session, new CloseReason(CloseReason.CloseCodes.NORMAL_CLOSURE, "end"));
        assertEquals(List.of("open:" + session.getId(), "error:wrong format", "close:end"), target.events);
    }
}
