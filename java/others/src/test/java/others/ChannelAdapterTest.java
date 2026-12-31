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

class ChannelAdapterTest {
    static class Key extends SelectionKey {
        final SelectionKey delegate;
        Key(SelectionKey delegate) { super(); this.delegate = delegate; }
        public SelectableChannel channel() { return delegate.channel(); }
        public Selector selector() { return delegate.selector(); }
        public boolean isValid() { return delegate.isValid(); }
        public void cancel() { delegate.cancel(); }
        public int interestOps() { return delegate.interestOps(); }
        public SelectionKey interestOps(int ops) { delegate.interestOps(ops); return this; }
        public int readyOps() { return delegate.readyOps(); }
    }

    static class Poller extends Selector {
        final Selector delegate;
        Poller(Selector delegate) { super(); this.delegate = delegate; }
        public boolean isOpen() { return delegate.isOpen(); }
        public SelectorProvider provider() { return delegate.provider(); }
        public Set<SelectionKey> keys() { return delegate.keys(); }
        public Set<SelectionKey> selectedKeys() { return delegate.selectedKeys(); }
        public int selectNow() throws IOException { return delegate.selectNow(); }
        public int select(long timeout) throws IOException { return delegate.select(timeout); }
        public int select() throws IOException { return delegate.select(); }
        public Selector wakeup() { return delegate.wakeup(); }
        public void close() throws IOException { delegate.close(); }
    }

    static class Source extends SelectableChannel {
        final SelectableChannel delegate;
        Source(SelectableChannel delegate) { super(); this.delegate = delegate; }
        public SelectorProvider provider() { return delegate.provider(); }
        public int validOps() { return delegate.validOps(); }
        public boolean isRegistered() { return delegate.isRegistered(); }
        public SelectionKey keyFor(Selector sel) { return delegate.keyFor(sel); }
        public SelectionKey register(Selector sel, int ops, Object att) throws ClosedChannelException {
            return delegate.register(sel, ops, att);
        }
        public SelectableChannel configureBlocking(boolean block) throws IOException {
            delegate.configureBlocking(block); return this;
        }
        public boolean isBlocking() { return delegate.isBlocking(); }
        public Object blockingLock() { return delegate.blockingLock(); }
        protected void implCloseChannel() throws IOException { delegate.close(); }
    }

    static class Disk extends FileChannel {
        final FileChannel delegate;
        Disk(FileChannel delegate) { super(); this.delegate = delegate; }
        public int read(ByteBuffer dst) throws IOException { return delegate.read(dst); }
        public long read(ByteBuffer[] dsts, int offset, int length) throws IOException {
            return delegate.read(dsts, offset, length);
        }
        public int write(ByteBuffer src) throws IOException { return delegate.write(src); }
        public long write(ByteBuffer[] srcs, int offset, int length) throws IOException {
            return delegate.write(srcs, offset, length);
        }
        public long position() throws IOException { return delegate.position(); }
        public FileChannel position(long newPosition) throws IOException {
            delegate.position(newPosition); return this;
        }
        public long size() throws IOException { return delegate.size(); }
        public FileChannel truncate(long size) throws IOException { delegate.truncate(size); return this; }
        public void force(boolean metaData) throws IOException { delegate.force(metaData); }
        public long transferTo(long position, long count, WritableByteChannel target) throws IOException {
            return delegate.transferTo(position, count, target);
        }
        public long transferFrom(ReadableByteChannel src, long position, long count) throws IOException {
            return delegate.transferFrom(src, position, count);
        }
        public int read(ByteBuffer dst, long position) throws IOException {
            return delegate.read(dst, position);
        }
        public int write(ByteBuffer src, long position) throws IOException {
            return delegate.write(src, position);
        }
        public MappedByteBuffer map(MapMode mode, long position, long size) throws IOException {
            return delegate.map(mode, position, size);
        }
        public FileLock lock(long position, long size, boolean shared) throws IOException {
            return delegate.lock(position, size, shared);
        }
        public FileLock tryLock(long position, long size, boolean shared) throws IOException {
            return delegate.tryLock(position, size, shared);
        }
        protected void implCloseChannel() throws IOException { delegate.close(); }
    }

    static class Listener extends ServerSocketChannel {
        final ServerSocketChannel delegate;
        Listener(ServerSocketChannel delegate) { super(delegate.provider()); this.delegate = delegate; }
        public ServerSocketChannel bind(SocketAddress local, int backlog) throws IOException {
            delegate.bind(local, backlog); return this;
        }
        public <T> ServerSocketChannel setOption(SocketOption<T> name, T value) throws IOException {
            delegate.setOption(name, value); return this;
        }
        public ServerSocket socket() { return delegate.socket(); }
        public SocketChannel accept() throws IOException { return delegate.accept(); }
        public SocketAddress getLocalAddress() throws IOException { return delegate.getLocalAddress(); }
        public <T> T getOption(SocketOption<T> key) throws IOException { return delegate.getOption(key); }
        public Set<SocketOption<?>> supportedOptions() { return delegate.supportedOptions(); }
        protected void implCloseSelectableChannel() throws IOException { delegate.close(); }
        protected void implConfigureBlocking(boolean block) throws IOException { delegate.configureBlocking(block); }
    }

    static class Client extends SocketChannel {
        final SocketChannel delegate;
        Client(SocketChannel delegate) { super(delegate.provider()); this.delegate = delegate; }
        public SocketChannel bind(SocketAddress local) throws IOException { delegate.bind(local); return this; }
        public <T> SocketChannel setOption(SocketOption<T> name, T value) throws IOException {
            delegate.setOption(name, value); return this;
        }
        public SocketChannel shutdownInput() throws IOException { delegate.shutdownInput(); return this; }
        public SocketChannel shutdownOutput() throws IOException { delegate.shutdownOutput(); return this; }
        public Socket socket() { return delegate.socket(); }
        public boolean isConnected() { return delegate.isConnected(); }
        public boolean isConnectionPending() { return delegate.isConnectionPending(); }
        public boolean connect(SocketAddress remote) throws IOException { return delegate.connect(remote); }
        public boolean finishConnect() throws IOException { return delegate.finishConnect(); }
        public SocketAddress getRemoteAddress() throws IOException { return delegate.getRemoteAddress(); }
        public int read(ByteBuffer dst) throws IOException { return delegate.read(dst); }
        public long read(ByteBuffer[] dsts, int offset, int length) throws IOException {
            return delegate.read(dsts, offset, length);
        }
        public int write(ByteBuffer src) throws IOException { return delegate.write(src); }
        public long write(ByteBuffer[] srcs, int offset, int length) throws IOException {
            return delegate.write(srcs, offset, length);
        }
        public SocketAddress getLocalAddress() throws IOException { return delegate.getLocalAddress(); }
        public <T> T getOption(SocketOption<T> key) throws IOException { return delegate.getOption(key); }
        public Set<SocketOption<?>> supportedOptions() { return delegate.supportedOptions(); }
        protected void implCloseSelectableChannel() throws IOException { delegate.close(); }
        protected void implConfigureBlocking(boolean block) throws IOException { delegate.configureBlocking(block); }
    }

    static class Packets extends DatagramChannel {
        final DatagramChannel delegate;
        Packets(DatagramChannel delegate) { super(delegate.provider()); this.delegate = delegate; }
        public DatagramChannel bind(SocketAddress local) throws IOException { delegate.bind(local); return this; }
        public <T> DatagramChannel setOption(SocketOption<T> name, T value) throws IOException {
            delegate.setOption(name, value); return this;
        }
        public DatagramSocket socket() { return delegate.socket(); }
        public boolean isConnected() { return delegate.isConnected(); }
        public DatagramChannel connect(SocketAddress remote) throws IOException {
            delegate.connect(remote); return this;
        }
        public DatagramChannel disconnect() throws IOException { delegate.disconnect(); return this; }
        public SocketAddress getRemoteAddress() throws IOException { return delegate.getRemoteAddress(); }
        public SocketAddress receive(ByteBuffer dst) throws IOException { return delegate.receive(dst); }
        public int send(ByteBuffer src, SocketAddress target) throws IOException {
            return delegate.send(src, target);
        }
        public int read(ByteBuffer dst) throws IOException { return delegate.read(dst); }
        public long read(ByteBuffer[] dsts, int offset, int length) throws IOException {
            return delegate.read(dsts, offset, length);
        }
        public int write(ByteBuffer src) throws IOException { return delegate.write(src); }
        public long write(ByteBuffer[] srcs, int offset, int length) throws IOException {
            return delegate.write(srcs, offset, length);
        }
        public SocketAddress getLocalAddress() throws IOException { return delegate.getLocalAddress(); }
        public MembershipKey join(InetAddress group, NetworkInterface network) throws IOException {
            return new Member(delegate.join(group, network));
        }
        public MembershipKey join(InetAddress group, NetworkInterface network, InetAddress source) throws IOException {
            return new Member(delegate.join(group, network, source));
        }
        void closeTransport() throws IOException { super.implCloseChannel(); }
        public <T> T getOption(SocketOption<T> key) throws IOException { return delegate.getOption(key); }
        public Set<SocketOption<?>> supportedOptions() { return delegate.supportedOptions(); }
        protected void implCloseSelectableChannel() throws IOException { delegate.close(); }
        protected void implConfigureBlocking(boolean block) throws IOException { delegate.configureBlocking(block); }
    }

    static class Member extends MembershipKey {
        final MembershipKey delegate;
        Member(MembershipKey delegate) { super(); this.delegate = delegate; }
        public boolean isValid() { return delegate.isValid(); }
        public void drop() { delegate.drop(); }
        public MembershipKey block(InetAddress source) throws IOException { delegate.block(source); return this; }
        public MembershipKey unblock(InetAddress source) { delegate.unblock(source); return this; }
        public MulticastChannel channel() { return delegate.channel(); }
        public InetAddress group() { return delegate.group(); }
        public NetworkInterface networkInterface() { return delegate.networkInterface(); }
        public InetAddress sourceAddress() { return delegate.sourceAddress(); }
    }

    @Test void readableSelectionAndCancellationAreVisibleThroughAdapters() throws Exception {
        var pipe = Pipe.open();
        try (var input = new Source(pipe.source());
             var output = pipe.sink();
             var selector = new Poller(Selector.open())) {
            input.configureBlocking(false);
            var key = new Key(input.register(selector.delegate, SelectionKey.OP_READ));
            assertNull(key.attach("source"));
            assertEquals(0, selector.selectNow());
            output.write(ByteBuffer.wrap(new byte[]{3}));
            assertEquals(1, selector.select(5000));
            assertTrue(key.isReadable());
            assertEquals("source", key.attachment());
            assertEquals(SelectionKey.OP_READ, key.interestOpsAnd(0));
            assertEquals(0, key.interestOpsOr(SelectionKey.OP_READ));
            key.cancel();
            selector.selectNow();
            assertFalse(input.isRegistered());
            assertThrows(CancelledKeyException.class, key::isReadable);
        }
    }

    @Test void gatheringAndScatteringAdvanceTheSharedFilePosition(@TempDir Path dir) throws Exception {
        var path = dir.resolve("parts");
        try (var disk = new Disk(FileChannel.open(path, StandardOpenOption.CREATE,
                StandardOpenOption.READ, StandardOpenOption.WRITE))) {
            var first = ByteBuffer.wrap(new byte[]{1});
            var next = ByteBuffer.wrap(new byte[]{2, 3});
            assertEquals(3L, disk.write(new ByteBuffer[]{first, next}));
            assertEquals(3L, disk.position());
            disk.position(1);
            var out = ByteBuffer.allocate(2);
            assertEquals(2L, disk.read(new ByteBuffer[]{out}));
            assertArrayEquals(new byte[]{2, 3}, out.array());
            try (var lock = disk.tryLock()) { assertTrue(lock.overlaps(0, 3)); }
        }
    }

    @Test void blockingModeAndShutdownReachTheConnectedTransport() throws Exception {
        try (var server = new Listener(ServerSocketChannel.open());
             var client = new Client(SocketChannel.open())) {
            server.bind(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0));
            client.configureBlocking(false);
            assertFalse(client.delegate.isBlocking());
            client.configureBlocking(true);
            assertTrue(client.connect(server.getLocalAddress()));
            try (var accepted = server.accept()) {
                assertEquals(client.getLocalAddress(), accepted.getRemoteAddress());
                assertEquals(1, client.write(new ByteBuffer[]{ByteBuffer.wrap(new byte[]{9})}));
                client.shutdownOutput();
                var data = ByteBuffer.allocate(2);
                assertEquals(1, accepted.read(data));
                assertEquals(9, data.get(0));
                assertEquals(-1, accepted.read(data));
            }
        }
    }

    @Test void closingTheTransportDropsTheMulticastMembership() throws Exception {
        var address = InetAddress.getByName("127.0.0.1");
        var network = NetworkInterface.getByInetAddress(address);
        var group = InetAddress.getByAddress(new byte[]{(byte) 239, (byte) 255, 42, 9});
        try (var channel = new Packets(DatagramChannel.open(StandardProtocolFamily.INET))) {
            var key = channel.join(group, network);
            assertEquals(group, key.group());
            assertTrue(key.isValid());
            channel.closeTransport();
            assertFalse(channel.delegate.isOpen());
            assertFalse(key.isValid());
        }
    }
}
