// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Formatter;
import java.util.Locale;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static java.nio.charset.StandardCharsets.*;
import static org.junit.jupiter.api.Assertions.*;

class StreamBehaviorTest {
    @TempDir Path directory;

    @Test
    void randomAccessFieldsRoundTripInBigEndianOrder() throws Exception {
        try (var file = new RandomAccessFile(directory.resolve("data").toFile(), "rw")) {
            file.writeBoolean(true);
            file.writeByte(-2);
            file.writeChar('Ω');
            file.writeFloat(-0.0f);
            file.writeDouble(1.25);
            file.writeBytes("AB");
            file.writeChars("CD");
            assertEquals(22, file.length());
            file.seek(0);
            assertTrue(file.readBoolean());
            assertEquals(-2, file.readByte());
            assertEquals('Ω', file.readChar());
            assertEquals(-0.0f, file.readFloat());
            assertEquals(1.25, file.readDouble());
            assertEquals(0x4142, file.readUnsignedShort());
            assertEquals('C', file.readChar());
            assertEquals('D', file.readChar());
            assertThrows(EOFException.class, file::readBoolean);
        }
    }

    @Test
    void byteStreamsDistinguishPartialAndExactSkip() throws Exception {
        byte[] source = {1, 2, 3, 4};
        var buffered = new BufferedInputStream(new ByteArrayInputStream(source));
        assertTrue(buffered.markSupported());
        assertEquals(4, buffered.available());
        assertEquals(2, buffered.skip(2));
        assertEquals(2, buffered.available());
        InputStream stream = buffered;
        assertThrows(EOFException.class, () -> stream.skipNBytes(3));
        assertEquals(-1, stream.read());
        var sequence = new SequenceInputStream(new ByteArrayInputStream(source), new ByteArrayInputStream(source));
        var output = new ByteArrayOutputStream();
        assertEquals(8, sequence.transferTo(output));
        assertArrayEquals(new byte[]{1, 2, 3, 4, 1, 2, 3, 4}, output.toByteArray());
        var pushback = new PushbackInputStream(new ByteArrayInputStream(source));
        pushback.mark(4);
        assertThrows(IOException.class, pushback::reset);
    }

    @Test
    void dataInputReadFullyDetectsTruncation() throws IOException {
        var bytes = new ByteArrayOutputStream();
        var data = new DataOutputStream(bytes);
        data.writeChar('Ω');
        FilterOutputStream stream = data;
        stream.write(42);
        stream.flush();
        DataInput input = new DataInputStream(new ByteArrayInputStream(bytes.toByteArray()));
        byte[] letter = new byte[2];
        input.readFully(letter);
        assertArrayEquals(new byte[]{3, (byte) 0xa9}, letter);
        assertEquals(1, input.skipBytes(42));
        assertThrows(EOFException.class, () -> input.readFully(letter));
    }

    @Test
    void pipeEndpointsPreserveOrderAfterWriterClose() throws IOException {
        PipedOutputStream bytes = new PipedOutputStream();
        try (var input = new PipedInputStream(bytes)) {
            bytes.write(new byte[]{7, 9});
            bytes.close();
            assertArrayEquals(new byte[]{7, 9}, input.readAllBytes());
        }
        PipedWriter characters = new PipedWriter();
        try (var reader = new PipedReader(characters)) {
            characters.write("東京");
            characters.close();
            assertEquals('東', reader.read());
            assertEquals('京', reader.read());
            assertEquals(-1, reader.read());
        }
    }

    @Test
    void characterBuffersAndMarksUseUtf16Positions() throws IOException {
        var chars = new CharArrayWriter();
        chars.append('α');
        var writer = new BufferedWriter(chars);
        writer.write("βγ");
        assertEquals("α", chars.toString());
        Flushable flushable = writer;
        flushable.flush();
        assertEquals("αβγ", chars.toString());
        Reader reader = Reader.of(chars.toString());
        assertEquals('α', reader.read());
        reader.mark(2);
        assertEquals('β', reader.read());
        reader.reset();
        assertEquals('β', reader.read());
        StringReader text = new StringReader("abc");
        text.mark(1);
        assertEquals('a', text.read());
        text.reset();
        assertEquals('a', text.read());
    }

    @Test
    void appendAndOverwriteRespectFileEncoding() throws IOException {
        File file = directory.resolve("values").toFile();
        try (FileWriter out = new FileWriter(file, UTF_8)) { out.write("α"); }
        try (FileWriter out = new FileWriter(file.getPath(), UTF_8, true)) { out.write("β"); }
        try (FileReader in = new FileReader(file, UTF_8)) {
            assertEquals('α', in.read());
            assertEquals('β', in.read());
        }
        try (FileWriter out = new FileWriter(file.getPath(), UTF_8)) { out.write("A"); }
        try (FileWriter out = new FileWriter(file.getPath(), true)) { out.write("B"); }
        try (FileOutputStream out = new FileOutputStream(file, true)) { out.write('C'); }
        try (FileReader in = new FileReader(file.getPath(), UTF_8)) {
            assertEquals('A', in.read());
            assertEquals('B', in.read());
            assertEquals('C', in.read());
        }
        try (FileInputStream in = new FileInputStream(file)) {
            assertArrayEquals(new byte[]{65, 66, 67}, in.readNBytes(5));
        }
        assertEquals(directory.toString(), file.getParent());
        assertEquals(0, file.compareTo(new File(directory.toFile(), "values")));
    }

    @ParameterizedTest
    @ValueSource(ints = {0, 1, 2, 3, 4, 5})
    void printStreamFileConstructorsTruncateExistingContent(int mode) throws IOException {
        File file = Files.writeString(directory.resolve("text"), "previous").toFile();
        try (PrintStream out = switch (mode) {
            case 0 -> new PrintStream(file);
            case 1 -> new PrintStream(file.getPath());
            case 2 -> new PrintStream(file, "UTF-8");
            case 3 -> new PrintStream(file.getPath(), "UTF-8");
            case 4 -> new PrintStream(file, UTF_8);
            default -> new PrintStream(file.getPath(), UTF_8);
        }) {
            out.print(1.5f);
            out.print(new char[]{' '});
            out.print(2.25d);
            out.append(':').append("abc", 1, 3).append("!");
        }
        assertEquals("1.5 2.25:bc!", Files.readString(file.toPath()));
    }

    @ParameterizedTest
    @ValueSource(ints = {0, 1, 2, 3, 4})
    void formatterFileConstructorsWriteFormattedData(int mode) throws IOException {
        File file = directory.resolve("text").toFile();
        try (Formatter formatter = switch (mode) {
            case 0 -> new Formatter(file);
            case 1 -> new Formatter(file.getPath());
            case 2 -> new Formatter(file, "UTF-8", Locale.ROOT);
            case 3 -> new Formatter(file.getPath(), "UTF-8", Locale.ROOT);
            default -> new Formatter(file.getPath(), UTF_8, Locale.ROOT);
        }) {
            formatter.format(Locale.ROOT, "%04d", 42);
        }
        assertEquals("0042", Files.readString(file.toPath()));
    }

    @Test
    void printMethodsKeepRawBytesSeparateFromFormattedText() {
        var bytes = new ByteArrayOutputStream();
        try (PrintStream out = new PrintStream(bytes, true, UTF_8)) {
            assertEquals(UTF_8, out.charset());
            out.writeBytes(new byte[]{65, 66});
            out.format("%s", "Ω");
            out.format(Locale.ROOT, " %.2f", 1.5);
        }
        assertEquals("ABΩ 1.50", bytes.toString(UTF_8));
        var chars = new StringWriter();
        PrintWriter writer = new PrintWriter(chars);
        writer.print('A');
        writer.print(42L);
        writer.print(2.5f);
        writer.print(7.25d);
        writer.println(3.5f);
        assertEquals("A422.57.253.5" + System.lineSeparator(), chars.toString());
    }
}
