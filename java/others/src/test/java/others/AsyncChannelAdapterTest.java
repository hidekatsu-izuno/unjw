// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.net.*;
import java.nio.*;
import java.nio.channels.*;
import java.nio.channels.spi.*;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class AsyncChannelAdapterTest {
    static class Provider extends AsynchronousChannelProvider {
        final AsynchronousChannelProvider delegate;
        Provider(AsynchronousChannelProvider delegate) { super(); this.delegate = delegate; }
        public AsynchronousChannelGroup openAsynchronousChannelGroup(int nThreads, ThreadFactory threadFactory)
                throws IOException {
            return delegate.openAsynchronousChannelGroup(nThreads, threadFactory);
        }
        public AsynchronousChannelGroup openAsynchronousChannelGroup(ExecutorService executor, int initialSize)
                throws IOException {
            return delegate.openAsynchronousChannelGroup(executor, initialSize);
        }
        public AsynchronousServerSocketChannel openAsynchronousServerSocketChannel(AsynchronousChannelGroup group)
                throws IOException {
            return delegate.openAsynchronousServerSocketChannel(group);
        }
        public AsynchronousSocketChannel openAsynchronousSocketChannel(AsynchronousChannelGroup group)
                throws IOException {
            return delegate.openAsynchronousSocketChannel(group);
        }
    }

    static class Listener extends AsynchronousServerSocketChannel {
        final AsynchronousServerSocketChannel delegate;
        Listener(AsynchronousServerSocketChannel delegate) { super(delegate.provider()); this.delegate = delegate; }
        public AsynchronousServerSocketChannel bind(SocketAddress local, int backlog) throws IOException {
            delegate.bind(local, backlog); return this;
        }
        public <T> AsynchronousServerSocketChannel setOption(SocketOption<T> name, T value) throws IOException {
            delegate.setOption(name, value); return this;
        }
        public <A> void accept(A attachment, CompletionHandler<AsynchronousSocketChannel,? super A> handler) {
            delegate.accept(attachment, handler);
        }
        public Future<AsynchronousSocketChannel> accept() { return delegate.accept(); }
        public SocketAddress getLocalAddress() throws IOException { return delegate.getLocalAddress(); }
        public <T> T getOption(SocketOption<T> key) throws IOException { return delegate.getOption(key); }
        public Set<SocketOption<?>> supportedOptions() { return delegate.supportedOptions(); }
        public void close() throws IOException { delegate.close(); }
        public boolean isOpen() { return delegate.isOpen(); }
    }

    static class Client extends AsynchronousSocketChannel {
        final AsynchronousSocketChannel delegate;
        Client(AsynchronousSocketChannel delegate) { super(delegate.provider()); this.delegate = delegate; }
        public AsynchronousSocketChannel bind(SocketAddress local) throws IOException {
            delegate.bind(local); return this;
        }
        public <T> AsynchronousSocketChannel setOption(SocketOption<T> name, T value) throws IOException {
            delegate.setOption(name, value); return this;
        }
        public AsynchronousSocketChannel shutdownInput() throws IOException { delegate.shutdownInput(); return this; }
        public AsynchronousSocketChannel shutdownOutput() throws IOException {
            delegate.shutdownOutput(); return this;
        }
        public SocketAddress getRemoteAddress() throws IOException { return delegate.getRemoteAddress(); }
        public <A> void connect(SocketAddress remote, A attachment, CompletionHandler<Void,? super A> handler) {
            delegate.connect(remote, attachment, handler);
        }
        public Future<Void> connect(SocketAddress remote) { return delegate.connect(remote); }
        public <A> void read(ByteBuffer dst, long timeout, TimeUnit unit, A attachment, CompletionHandler<Integer,? super A> handler) {
            delegate.read(dst, timeout, unit, attachment, handler);
        }
        public Future<Integer> read(ByteBuffer dst) { return delegate.read(dst); }
        public <A> void read(ByteBuffer[] dsts, int offset, int length, long timeout, TimeUnit unit, A attachment, CompletionHandler<Long,? super A> handler) {
            delegate.read(dsts, offset, length, timeout, unit, attachment, handler);
        }
        public <A> void write(ByteBuffer src, long timeout, TimeUnit unit, A attachment, CompletionHandler<Integer,? super A> handler) {
            delegate.write(src, timeout, unit, attachment, handler);
        }
        public Future<Integer> write(ByteBuffer src) { return delegate.write(src); }
        public <A> void write(ByteBuffer[] srcs, int offset, int length, long timeout, TimeUnit unit, A attachment, CompletionHandler<Long,? super A> handler) {
            delegate.write(srcs, offset, length, timeout, unit, attachment, handler);
        }
        public SocketAddress getLocalAddress() throws IOException { return delegate.getLocalAddress(); }
        public <T> T getOption(SocketOption<T> key) throws IOException { return delegate.getOption(key); }
        public Set<SocketOption<?>> supportedOptions() { return delegate.supportedOptions(); }
        public void close() throws IOException { delegate.close(); }
        public boolean isOpen() { return delegate.isOpen(); }
    }

    static class Disk extends AsynchronousFileChannel {
        final AsynchronousFileChannel delegate;
        Disk(AsynchronousFileChannel delegate) { super(); this.delegate = delegate; }
        public long size() throws IOException { return delegate.size(); }
        public AsynchronousFileChannel truncate(long size) throws IOException {
            delegate.truncate(size); return this;
        }
        public void force(boolean metaData) throws IOException { delegate.force(metaData); }
        public <A> void lock(long position, long size, boolean shared, A attachment, CompletionHandler<FileLock,? super A> handler) {
            delegate.lock(position, size, shared, attachment, handler);
        }
        public Future<FileLock> lock(long position, long size, boolean shared) {
            return delegate.lock(position, size, shared);
        }
        public FileLock tryLock(long position, long size, boolean shared) throws IOException {
            return delegate.tryLock(position, size, shared);
        }
        public <A> void read(ByteBuffer dst, long position, A attachment, CompletionHandler<Integer,? super A> handler) {
            delegate.read(dst, position, attachment, handler);
        }
        public Future<Integer> read(ByteBuffer dst, long position) { return delegate.read(dst, position); }
        public <A> void write(ByteBuffer src, long position, A attachment, CompletionHandler<Integer,? super A> handler) {
            delegate.write(src, position, attachment, handler);
        }
        public Future<Integer> write(ByteBuffer src, long position) { return delegate.write(src, position); }
        public void close() throws IOException { delegate.close(); }
        public boolean isOpen() { return delegate.isOpen(); }
    }

    @Test void privateGroupCarriesAByteThenSignalsEndOfStream() throws Exception {
        var provider = new Provider(AsynchronousChannelProvider.provider());
        var group = provider.openAsynchronousChannelGroup(1, Executors.defaultThreadFactory());
        try (var listener = new Listener(provider.openAsynchronousServerSocketChannel(group));
             var client = new Client(provider.openAsynchronousSocketChannel(group))) {
            listener.bind(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0));
            var accepted = listener.accept();
            client.connect(listener.getLocalAddress()).get(5, TimeUnit.SECONDS);
            try (var peer = accepted.get(5, TimeUnit.SECONDS)) {
                assertSame(provider.delegate, client.provider());
                assertEquals(peer.getRemoteAddress(), client.getLocalAddress());
                var sent = new CompletableFuture<String>();
                client.write(ByteBuffer.wrap(new byte[]{57}), "write", new CompletionHandler<Integer, String>() {
                    public void completed(Integer count, String tag) { sent.complete(tag + count); }
                    public void failed(Throwable cause, String tag) { sent.completeExceptionally(cause); }
                });
                assertEquals("write1", sent.get(5, TimeUnit.SECONDS));
                client.shutdownOutput();
                var buffer = ByteBuffer.allocate(2);
                assertEquals(1, peer.read(buffer).get(5, TimeUnit.SECONDS));
                assertEquals(57, buffer.get(0));
                assertEquals(-1, peer.read(buffer).get(5, TimeUnit.SECONDS));
            }
        } finally {
            group.shutdownNow();
            assertTrue(group.awaitTermination(5, TimeUnit.SECONDS));
        }
    }

    @Test void inheritedLockCoversTheWholeFileAndReleasesOnClose(@TempDir Path dir) throws Exception {
        var file = dir.resolve("data");
        Files.write(file, new byte[]{1, 2, 3});
        FileLock acquired;
        try (var disk = new Disk(AsynchronousFileChannel.open(file, StandardOpenOption.WRITE))) {
            acquired = disk.lock().get(5, TimeUnit.SECONDS);
            assertTrue(acquired.overlaps(1, 1));
            assertThrows(OverlappingFileLockException.class, disk::tryLock);
            assertEquals(1, disk.write(ByteBuffer.wrap(new byte[]{8}), 1).get(5, TimeUnit.SECONDS));
        }
        assertFalse(acquired.isValid());
        assertArrayEquals(new byte[]{1, 8, 3}, Files.readAllBytes(file));
    }
}
