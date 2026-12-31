// SPDX-License-Identifier: Apache-2.0
package others;

import java.net.*;
import java.nio.*;
import java.nio.channels.*;
import java.nio.file.*;
import java.util.concurrent.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class LocalChannelTransportTest {
    private static final InetAddress LOCAL = InetAddress.getLoopbackAddress();

    @Test void datagramSendUsesOnlyRemainingBytesAndReturnsSourceAddress() throws Exception {
        var address = new InetSocketAddress(LOCAL, 0);
        try (var sender = DatagramChannel.open().bind(address);
             var receiver = DatagramChannel.open().bind(address);
             var selector = Selector.open()) {
            sender.setOption(StandardSocketOptions.SO_SNDBUF, 4096);
            assertTrue(sender.getOption(StandardSocketOptions.SO_SNDBUF) >= 4096);
            receiver.configureBlocking(false).register(selector, SelectionKey.OP_READ);
            var payload = ByteBuffer.allocateDirect(4).putInt(0x11223344).flip().position(1).limit(3);
            assertEquals(2, sender.send(payload, receiver.getLocalAddress()));
            assertEquals(3, payload.position());
            assertEquals(1, selector.select(5000));
            var data = ByteBuffer.allocate(2);
            assertEquals(sender.getLocalAddress(), receiver.receive(data));
            assertArrayEquals(new byte[]{0x22, 0x33}, data.array());
        }
    }

    @Test void loopbackGroupMembershipControlsFiltersAndExpiresOnClose() throws Exception {
        var loop = InetAddress.getByAddress(new byte[]{127, 0, 0, 1});
        var network = NetworkInterface.getByInetAddress(loop);
        var group = InetAddress.getByAddress(new byte[]{(byte) 239, (byte) 255, 42, 7});
        MembershipKey specific;
        try (MulticastChannel channel = DatagramChannel.open(StandardProtocolFamily.INET)) {
            MembershipKey key = channel.join(group, network);
            assertSame(key, channel.join(group, network));
            assertEquals(group, key.group());
            assertSame(channel, key.channel());
            assertEquals(network, key.networkInterface());
            assertNull(key.sourceAddress());
            assertTrue(key.isValid());
            assertSame(key, key.block(loop));
            assertSame(key, key.unblock(loop));
            assertThrows(IllegalStateException.class, () -> key.unblock(loop));
            assertThrows(IllegalStateException.class, () -> channel.join(group, network, loop));
            key.drop();
            assertFalse(key.isValid());
            specific = channel.join(group, network, loop);
            assertEquals(loop, specific.sourceAddress());
            assertTrue(specific.isValid());
            assertThrows(IllegalStateException.class, () -> specific.block(loop));
        }
        assertFalse(specific.isValid());
    }

    private static class Result implements CompletionHandler<Integer, String> {
        final CompletableFuture<String> result = new CompletableFuture<>();
        public void completed(Integer count, String name) { result.complete(name + ":" + count); }
        public void failed(Throwable error, String name) { result.complete(name + ":" + error.getClass().getSimpleName()); }
    }

    private CompletionHandler<Integer, String> forwarding(Result target) {
        CompletionHandler<Integer, String> sink = target;
        return new CompletionHandler<>() {
            public void completed(Integer count, String name) { sink.completed(count, "sent-" + name); }
            public void failed(Throwable error, String name) { sink.failed(error, "failed-" + name); }
        };
    }

    @Test void asynchronousWriteDeliversAttachmentOnSuccessAndAfterClosure() throws Exception {
        try (var listener = AsynchronousServerSocketChannel.open().bind(new InetSocketAddress(LOCAL, 0));
             var client = AsynchronousSocketChannel.open()) {
            var accepted = listener.accept();
            client.connect(listener.getLocalAddress()).get(5, TimeUnit.SECONDS);
            try (var peer = accepted.get(5, TimeUnit.SECONDS)) {
                var first = new Result();
                client.write(ByteBuffer.wrap(new byte[]{42}), "first", forwarding(first));
                assertEquals("sent-first:1", first.result.get(5, TimeUnit.SECONDS));
                var data = ByteBuffer.allocate(1);
                assertEquals(1, peer.read(data).get(5, TimeUnit.SECONDS));
                assertEquals(42, data.get(0));
                client.close();
                var second = new Result();
                client.write(ByteBuffer.wrap(new byte[]{7}), "second", forwarding(second));
                assertEquals("failed-second:ClosedChannelException", second.result.get(5, TimeUnit.SECONDS));
            }
        }
    }

    @Test void asynchronousLockTracksItsOwnerAndRelease(@TempDir Path dir) throws Exception {
        try (var file = AsynchronousFileChannel.open(Files.createFile(dir.resolve("data")), StandardOpenOption.WRITE)) {
            class Region extends FileLock {
                boolean released;
                Region(long start, long length) { super(file, start, length, false); }
                public boolean isValid() { return !released && file.isOpen(); }
                public void release() { released = true; }
            }
            assertThrows(IllegalArgumentException.class, () -> new Region(-1, 1));
            assertThrows(IllegalArgumentException.class, () -> new Region(Long.MAX_VALUE, 1));
            FileLock lock = new Region(3, 5);
            assertNull(lock.channel());
            assertSame(file, lock.acquiredBy());
            assertTrue(lock.overlaps(7, 1));
            assertFalse(lock.overlaps(8, 1));
            assertTrue(lock.toString().endsWith("[3:5 exclusive valid]"));
            lock.close();
            assertTrue(lock.toString().endsWith("[3:5 exclusive invalid]"));
        }
    }
}
