// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class StreamOverrideTest {
    private static class InvalidRecord extends ObjectStreamException {
        InvalidRecord() { super(); }
        InvalidRecord(String message) { super(message); }
        InvalidRecord(Throwable cause) { super(cause); }
        InvalidRecord(String message, Throwable cause) { super(message, cause); }
    }

    @Test void streamFailuresPreserveCauseAndAllowLateInitializationOnlyWhenUnset() {
        var reason = new EOFException("short record");
        for (var error : List.of(new InvalidRecord(), new InvalidRecord("late"))) {
            assertSame(error, error.initCause(reason));
            assertSame(reason, error.getCause());
        }
        var implicit = new InvalidRecord(reason);
        assertEquals(reason.toString(), implicit.getMessage());
        assertThrows(IllegalStateException.class, () -> implicit.initCause(null));
        var explicit = new InvalidRecord("invalid header", reason);
        assertEquals("invalid header", explicit.getMessage());
        assertSame(reason, explicit.getCause());
    }

    @Test void overrideModeDispatchesWithoutSerializingAndValidatesBeforeDelivery() throws Exception {
        Deque<Object> queue = new ArrayDeque<>();
        class Sender extends ObjectOutputStream {
            Sender() throws IOException { super(); }
            protected void writeObjectOverride(Object value) throws IOException {
                super.writeObjectOverride(value);
                queue.addLast(value);
            }
        }
        class Receiver extends ObjectInputStream {
            Receiver() throws IOException { super(); }
            protected Object readObjectOverride() throws IOException, ClassNotFoundException {
                if (queue.isEmpty()) return super.readObjectOverride();
                Object value = queue.removeFirst();
                if (value instanceof ObjectInputValidation check) check.validateObject();
                return value;
            }
        }
        var sender = new Sender();
        var receiver = new Receiver();
        Object identity = new Object();
        sender.writeObject((ObjectInputValidation) () -> { throw new InvalidObjectException("bad"); });
        sender.writeObject(identity);
        assertEquals("bad", assertThrows(InvalidObjectException.class, receiver::readObject).getMessage());
        assertSame(identity, receiver.readObject());
        assertNull(receiver.readObject());
    }

    @Test void defaultBulkReadReturnsPartialCountWhenLaterByteFails() throws Exception {
        class Source extends InputStream {
            int offset;
            Source() { super(); }
            public int read() throws IOException {
                if (offset == 2) throw new IOException("truncated");
                return ++offset;
            }
        }
        class Sink extends OutputStream {
            final List<Integer> bytes = new ArrayList<>();
            Sink() { super(); }
            public void write(int value) { bytes.add(value & 255); }
        }
        var source = new Source();
        var sink = new Sink();
        byte[] data = new byte[6];
        int count = source.read(data, 1, 4);
        assertEquals(2, count);
        sink.write(data, 1, count);
        assertEquals(List.of(1, 2), sink.bytes);
        assertThrows(IOException.class, () -> source.read(data));
    }

    @Test void readerUsesItselfAsLockAndSkipStopsAtEnd() throws Exception {
        class Characters extends Reader {
            final StringReader input = new StringReader("abc");
            Characters() { super(); }
            public int read(char[] buffer, int offset, int count) throws IOException {
                assertSame(this, lock);
                return input.read(buffer, offset, count);
            }
            public void close() { input.close(); }
        }
        var reader = new Characters();
        assertEquals('a', reader.read());
        assertEquals(2, reader.skip(5));
        reader.close();
        assertThrows(IOException.class, reader::read);
    }
}
