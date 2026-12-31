// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SerializationHooksTest {
    private static class HeaderOutput extends ObjectOutputStream {
        HeaderOutput(OutputStream output) throws IOException { super(output); }
        @Override protected void writeStreamHeader() throws IOException {
            super.writeStreamHeader();
            writeShort(0x1234);
        }
        void commitBlock() throws IOException { super.drain(); }
    }

    private static class HeaderInput extends ObjectInputStream {
        HeaderInput(InputStream input) throws IOException { super(input); }
        @Override protected void readStreamHeader() throws IOException {
            super.readStreamHeader();
            if (readShort() != 0x1234) throw new StreamCorruptedException("unexpected format");
        }
    }

    @Test @SuppressWarnings("deprecation")
    void customHeaderAndMixedPrimitiveBlocksRoundTrip() throws Exception {
        var bytes = new ByteArrayOutputStream();
        var stream = new HeaderOutput(bytes);
        ObjectOutput output = stream;
        try {
            output.write(255);
            output.write(new byte[]{0, 4, 5, 0}, 1, 2);
            stream.write(10);
            stream.writeBytes("line\r\n");
            stream.commitBlock();
            assertTrue(bytes.size() > 6);
        } finally {
            output.close();
        }
        try (var input = new HeaderInput(new ByteArrayInputStream(bytes.toByteArray()))) {
            ObjectInput source = input;
            var block = new byte[3];
            assertEquals(3, source.read(block));
            assertArrayEquals(new byte[]{-1, 4, 5}, block);
            assertEquals("", input.readLine());
            assertEquals("line", input.readLine());
            assertNull(input.readLine());
        }
        var corrupt = bytes.toByteArray();
        corrupt[4] ^= 1;
        assertThrows(StreamCorruptedException.class, () -> new HeaderInput(new ByteArrayInputStream(corrupt)));
    }

    private static class Entry implements Serializable, ObjectInputValidation {
        @Serial private static final long serialVersionUID = 1L;
        boolean accepted;
        transient int checks;

        @Serial private void writeObject(ObjectOutputStream output) throws IOException {
            var fields = output.putFields();
            fields.put("accepted", accepted);
            output.writeFields();
        }

        @Serial private void readObject(ObjectInputStream input) throws IOException, ClassNotFoundException {
            input.defaultReadObject();
            input.registerValidation(this, 1);
        }

        public void validateObject() throws InvalidObjectException {
            checks++;
            if (!accepted) throw new InvalidObjectException("rejected");
        }
    }

    private Entry roundTrip(Entry entry) throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(entry); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            return (Entry) in.readObject();
        }
    }

    @Test void deferredValidationRunsOnTheRestoredInstance() throws Exception {
        Entry entry = new Entry();
        assertEquals("rejected", assertThrows(InvalidObjectException.class, () -> roundTrip(entry)).getMessage());
        assertEquals(0, entry.checks);
        entry.accepted = true;
        Entry copy = roundTrip(entry);
        assertEquals(1, copy.checks);
        assertTrue(copy.accepted);
    }

    @Test void printStreamErrorFlagCanBeClearedUntilTheNextFailure() {
        class Printer extends PrintStream {
            Printer() { super(OutputStream.nullOutputStream()); }
            void failWrite() { super.setError(); }
            void restore() { super.clearError(); }
        }
        var printer = new Printer();
        printer.failWrite();
        assertTrue(printer.checkError());
        printer.restore();
        assertFalse(printer.checkError());
        printer.close();
        printer.print("closed");
        assertTrue(printer.checkError());
    }
}
