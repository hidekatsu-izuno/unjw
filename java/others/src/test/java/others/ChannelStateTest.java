// SPDX-License-Identifier: Apache-2.0

package others;

import java.net.StandardProtocolFamily;
import java.nio.ByteBuffer;
import java.nio.channels.*;
import java.nio.channels.spi.*;
import java.util.concurrent.*;
import org.junit.jupiter.api.Test;
import static java.nio.channels.SelectionKey.*;
import static org.junit.jupiter.api.Assertions.*;

class ChannelStateTest {
    @Test
    void nonBlockingPipeSelectsOnlyAfterDataArrives() throws Exception {
        Pipe pipe = Pipe.open();
        try (Pipe.SourceChannel input = pipe.source();
             Pipe.SinkChannel output = pipe.sink();
             Selector selector = Selector.open()) {
            assertEquals(OP_READ, input.validOps());
            assertEquals(OP_WRITE, output.validOps());
            SelectableChannel channel = input;
            assertSame(selector.provider(), channel.provider());
            assertEquals(OP_READ, channel.validOps());
            assertTrue(channel.isBlocking());
            assertFalse(channel.isRegistered());
            assertSame(channel.blockingLock(), input.blockingLock());
            assertThrows(IllegalBlockingModeException.class, () -> channel.register(selector, OP_READ, "test"));
            channel.configureBlocking(false);
            SelectionKey key = channel.register(selector, OP_READ, "test");
            assertSame(key, channel.keyFor(selector));
            assertTrue(channel.isRegistered());
            assertEquals("test", key.attachment());
            assertEquals(0, selector.selectNow());
            assertEquals(1, output.write(ByteBuffer.wrap(new byte[]{42})));
            assertEquals(1, selector.select(5000));
            assertTrue(key.isReadable());
            assertFalse(key.isConnectable());
            assertThrows(IllegalBlockingModeException.class, () -> channel.configureBlocking(true));
            AbstractSelectionKey installed = assertInstanceOf(AbstractSelectionKey.class, key);
            assertTrue(installed.isValid());
            installed.cancel();
            assertFalse(installed.isValid());
            selector.selectNow();
            assertFalse(channel.isRegistered());
        }
    }

    @Test
    void scatteringAndGatheringHonorTheBufferWindow() throws Exception {
        Pipe pipe = Pipe.open();
        try (GatheringByteChannel out = pipe.sink(); ScatteringByteChannel in = pipe.source()) {
            ByteBuffer ignored = ByteBuffer.wrap(new byte[]{9});
            ByteBuffer[] parts = {ignored, ByteBuffer.wrap(new byte[]{1, 2}), ByteBuffer.wrap(new byte[]{3, 4})};
            assertEquals(4, out.write(parts, 1, 2));
            assertEquals(0, ignored.position());
            ByteBuffer first = ByteBuffer.allocate(1);
            ByteBuffer second = ByteBuffer.allocate(3);
            assertEquals(4, in.read(new ByteBuffer[]{ignored, first, second}, 1, 2));
            assertArrayEquals(new byte[]{1}, first.array());
            assertArrayEquals(new byte[]{2, 3, 4}, second.array());
            InterruptibleChannel writer = pipe.sink();
            writer.close();
            first.clear();
            assertEquals(-1, in.read(new ByteBuffer[]{first}));
        }
    }

    @Test
    void unconnectedDatagramsRejectStreamOperationsBeforeConsumingBytes() throws Exception {
        SelectorProvider provider = SelectorProvider.provider();
        try (DatagramChannel channel = provider.openDatagramChannel()) {
            assertNull(channel.getRemoteAddress());
            ByteBuffer data = ByteBuffer.allocate(2);
            ByteBuffer[] chunks = {data};
            assertThrows(NotYetConnectedException.class, () -> channel.read(data));
            assertThrows(NotYetConnectedException.class, () -> channel.read(chunks));
            assertThrows(NotYetConnectedException.class, () -> channel.read(chunks, 0, 1));
            assertThrows(NotYetConnectedException.class, () -> channel.write(chunks));
            assertThrows(NotYetConnectedException.class, () -> channel.write(chunks, 0, 1));
            assertEquals(0, data.position());
            MulticastChannel view = channel;
            view.close();
            assertFalse(channel.isOpen());
        }
    }

    @Test
    void providerReturnsUnboundChannels() throws Exception {
        SelectorProvider provider = SelectorProvider.provider();
        try (var client = provider.openSocketChannel();
             var ipv4 = provider.openSocketChannel(StandardProtocolFamily.INET);
             var server = provider.openServerSocketChannel();
             var listener = provider.openServerSocketChannel(StandardProtocolFamily.INET)) {
            assertFalse(client.isConnected());
            assertNull(ipv4.getRemoteAddress());
            assertNull(server.getLocalAddress());
            assertNull(listener.getLocalAddress());
            assertThrows(NotYetBoundException.class, server::accept);
        }
    }

    @Test
    void asyncGroupShutdownReleasesItsExecutor() throws Exception {
        var executor = Executors.newSingleThreadExecutor();
        try {
            var group = AsynchronousChannelProvider.provider().openAsynchronousChannelGroup(executor, 1);
            try (var channel = AsynchronousSocketChannel.open(group)) {
                assertThrows(NotYetConnectedException.class, channel::shutdownInput);
                assertFalse(group.isShutdown());
            } finally {
                group.shutdownNow();
            }
            assertTrue(group.awaitTermination(5, TimeUnit.SECONDS));
            assertTrue(executor.isShutdown());
        } finally {
            executor.shutdownNow();
        }
    }

    @Test
    void closingAChannelCallsItsImplementationExactlyOnce() throws Exception {
        class Channel extends AbstractInterruptibleChannel {
            int closes;
            Channel() { super(); }
            protected void implCloseChannel() {
                InvocationEvidence.callback();
                closes++;
            }
            void finishAfterClose() throws Exception {
                begin();
                try { close(); } finally { end(false); }
            }
        }
        Channel channel = new Channel();
        assertThrows(AsynchronousCloseException.class, channel::finishAfterClose);
        channel.close();
        assertEquals(1, channel.closes);
        assertFalse(channel.isOpen());
    }
}
