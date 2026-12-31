// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.net.ProtocolFamily;
import java.nio.ByteBuffer;
import java.nio.channels.*;
import java.nio.channels.spi.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.nio.channels.SelectionKey.*;
import static org.junit.jupiter.api.Assertions.*;

class PipeProviderTest {
    // Use the JDK pipe for transport. Track the SPI callbacks on its public endpoints.
    static class Provider extends SelectorProvider {
        Provider() { super(); }
        public Pipe openPipe() throws IOException { return new TrackedPipe(this, Pipe.open()); }
        public AbstractSelector openSelector() { return new Registry(this); }
        public SocketChannel openSocketChannel() { throw new UnsupportedOperationException(); }
        public ServerSocketChannel openServerSocketChannel() { throw new UnsupportedOperationException(); }
        public DatagramChannel openDatagramChannel() { throw new UnsupportedOperationException(); }
        public DatagramChannel openDatagramChannel(ProtocolFamily family) { throw new UnsupportedOperationException(); }
    }

    static class TrackedPipe extends Pipe {
        final List<String> events = new ArrayList<>();
        final SourceChannel source;
        final SinkChannel sink;
        TrackedPipe(SelectorProvider provider, Pipe transport) {
            super();
            class Input extends SourceChannel {
                Input() { super(provider); }
                public int read(ByteBuffer dst) throws IOException { return transport.source().read(dst); }
                public long read(ByteBuffer[] dst) throws IOException { return transport.source().read(dst); }
                public long read(ByteBuffer[] dst, int i, int n) throws IOException {
                    return transport.source().read(dst, i, n);
                }
                protected void implConfigureBlocking(boolean block) throws IOException {
                    InvocationEvidence.callback();
                    transport.source().configureBlocking(block);
                    events.add("blocking=" + block);
                }
                protected void implCloseSelectableChannel() throws IOException {
                    InvocationEvidence.callback();
                    transport.source().close();
                    events.add("input closed");
                }
            }
            class Output extends SinkChannel {
                Output() { super(provider); }
                public int write(ByteBuffer src) throws IOException { return transport.sink().write(src); }
                public long write(ByteBuffer[] src) throws IOException { return transport.sink().write(src); }
                public long write(ByteBuffer[] src, int i, int n) throws IOException {
                    return transport.sink().write(src, i, n);
                }
                protected void implConfigureBlocking(boolean block) throws IOException {
                    transport.sink().configureBlocking(block);
                }
                protected void implCloseSelectableChannel() throws IOException {
                    transport.sink().close();
                    events.add("output closed");
                }
            }
            source = new Input();
            sink = new Output();
        }
        public SourceChannel source() { return source; }
        public SinkChannel sink() { return sink; }
    }

    // This selector supports registration and cancellation only, with no readiness events.
    static class Registry extends AbstractSelector {
        final Set<SelectionKey> active = new HashSet<>();
        int closes;
        Registry(SelectorProvider provider) { super(provider); }
        class Key extends AbstractSelectionKey {
            private final SelectableChannel channel;
            int operations;
            Key(SelectableChannel channel, int ops) {
                super();
                this.channel = channel;
                operations = ops;
            }
            public SelectableChannel channel() { return channel; }
            public Selector selector() { return Registry.this; }
            public int interestOps() { return operations; }
            public int readyOps() { return 0; }
            public SelectionKey interestOps(int ops) {
                if (!isValid()) throw new CancelledKeyException();
                operations = ops;
                return this;
            }
        }
        protected SelectionKey register(AbstractSelectableChannel channel, int ops, Object attachment) {
            InvocationEvidence.callback();
            var key = new Key(channel, ops);
            key.attach(attachment);
            active.add(key);
            return key;
        }
        protected void implCloseSelector() {
            InvocationEvidence.callback();
            closes++;
            active.forEach(SelectionKey::cancel);
            drain();
        }
        private void drain() {
            var cancelled = cancelledKeys();
            synchronized (cancelled) {
                for (SelectionKey key : cancelled) {
                    deregister((Key) key);
                    active.remove(key);
                }
                cancelled.clear();
            }
        }
        public Set<SelectionKey> keys() { return Collections.unmodifiableSet(active); }
        public Set<SelectionKey> selectedKeys() { return Set.of(); }
        public int selectNow() { drain(); return 0; }
        public int select(long timeout) { throw new UnsupportedOperationException(); }
        public int select() { throw new UnsupportedOperationException(); }
        public Selector wakeup() { return this; }
    }

    @Test void reRegistrationUpdatesAttachmentAndClosingInputCancelsItsKey() throws Exception {
        var provider = new Provider();
        var pipe = assertInstanceOf(TrackedPipe.class, provider.openPipe());
        var selector = assertInstanceOf(Registry.class, provider.openSelector());
        try (selector; var input = pipe.source(); var output = pipe.sink()) {
            assertSame(provider, input.provider());
            assertSame(provider, output.provider());
            assertThrows(IllegalBlockingModeException.class, () -> input.register(selector, OP_READ));
            input.configureBlocking(false).configureBlocking(false);
            var key = input.register(selector, OP_READ, "initial");
            assertSame(key, input.register(selector, 0, "paused"));
            assertEquals("paused", key.attachment());
            assertEquals(0, key.interestOps());
            assertEquals(Set.of(key), selector.keys());
            assertEquals(1, output.write(ByteBuffer.wrap(new byte[]{42})));
            var buffer = ByteBuffer.allocate(1);
            assertEquals(1, input.read(buffer));
            assertEquals(42, buffer.get(0));
            input.close();
            assertFalse(key.isValid());
            assertTrue(input.isRegistered());
            selector.selectNow();
            assertFalse(input.isRegistered());
            assertTrue(selector.keys().isEmpty());
        }
        selector.close();
        assertEquals(1, selector.closes);
        assertEquals(List.of("blocking=false", "input closed", "output closed"), pipe.events);
    }

    @Test void selectorCloseDeregistersButDoesNotCloseChannel() throws Exception {
        var provider = new Provider();
        var pipe = provider.openPipe();
        try (var input = pipe.source(); var output = pipe.sink(); var selector = provider.openSelector()) {
            var key = input.configureBlocking(false).register(selector, OP_READ);
            selector.close();
            assertFalse(key.isValid());
            assertNull(input.keyFor(selector));
            assertTrue(input.configureBlocking(true).isOpen());
            output.close();
            assertEquals(-1, input.read(ByteBuffer.allocate(1)));
        }
    }
}
