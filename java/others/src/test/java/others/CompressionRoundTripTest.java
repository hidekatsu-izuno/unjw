// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.nio.ByteBuffer;
import java.util.Arrays;
import java.util.zip.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static java.nio.charset.StandardCharsets.UTF_8;
import static org.junit.jupiter.api.Assertions.*;

class CompressionRoundTripTest {
    private static final byte[] DATA = "123456789".getBytes(UTF_8);
    private static final byte[] DICT = "record:12345".getBytes(UTF_8);

    @Test
    void checksumsMatchKnownValuesAcrossUpdates() {
        Adler32 adler = new Adler32();
        adler.update(DATA[0]);
        adler.update(DATA, 1, DATA.length - 1);
        assertEquals(0x091e01deL, adler.getValue());
        adler.reset();
        assertEquals(1L, adler.getValue());
        CRC32C crc = new CRC32C();
        crc.update(DATA[0]);
        crc.update(DATA, 1, 3);
        ByteBuffer rest = ByteBuffer.wrap(DATA, 4, DATA.length - 4);
        crc.update(rest);
        assertFalse(rest.hasRemaining());
        assertEquals(0xe3069283L, crc.getValue());
        crc.reset();
        assertEquals(0L, crc.getValue());
    }

    @ParameterizedTest
    @ValueSource(ints = {0, 1, 2})
    void dictionaryIsRequiredBeforeDecoding(int mode) throws Exception {
        byte[] encoded = new byte[128];
        byte[] output = new byte[DATA.length + 2];
        try (Deflater encoder = new Deflater(6, false); Inflater decoder = new Inflater(false)) {
            if (mode == 0) {
                encoder.setDictionary(DICT);
                encoder.setInput(DATA);
            } else if (mode == 1) {
                encoder.setDictionary(DICT, 0, DICT.length);
                encoder.setInput(DATA, 0, DATA.length);
            } else {
                encoder.setDictionary(ByteBuffer.wrap(DICT));
                encoder.setInput(ByteBuffer.wrap(DATA));
            }
            encoder.finish();
            int size = switch (mode) {
                case 0 -> encoder.deflate(encoded);
                case 1 -> encoder.deflate(encoded, 0, encoded.length);
                default -> encoder.deflate(ByteBuffer.wrap(encoded));
            };
            assertTrue(encoder.finished());
            assertEquals(DATA.length, encoder.getTotalIn());
            assertEquals(size, encoder.getTotalOut());
            assertEquals(0x091e01de, encoder.getAdler());
            assertTrue(decoder.needsInput());
            if (mode == 2) decoder.setInput(ByteBuffer.wrap(encoded, 0, size));
            else decoder.setInput(encoded, 0, size);
            assertEquals(0, decoder.inflate(output, 1, DATA.length));
            assertTrue(decoder.needsDictionary());
            Adler32 checksum = new Adler32();
            checksum.update(DICT);
            assertEquals((int) checksum.getValue(), decoder.getAdler());
            assertThrows(IllegalArgumentException.class, () -> decoder.setDictionary(DATA));
            if (mode == 0) decoder.setDictionary(DICT);
            else if (mode == 1) decoder.setDictionary(DICT, 0, DICT.length);
            else decoder.setDictionary(ByteBuffer.wrap(DICT));
            assertFalse(decoder.needsDictionary());
            ByteBuffer destination = ByteBuffer.wrap(output, 1, DATA.length);
            assertEquals(DATA.length, decoder.inflate(destination));
            assertEquals(DATA.length + 1, destination.position());
            assertArrayEquals(DATA, Arrays.copyOfRange(output, 1, output.length - 1));
            assertEquals(size, decoder.getTotalIn());
            assertEquals(DATA.length, decoder.getTotalOut());
            assertTrue(decoder.finished());
        }
    }

    @Test
    void invalidCompressionOptionsFailBeforeWriting() {
        Deflater encoder = new Deflater();
        Inflater decoder = new Inflater();
        try {
            assertThrows(IllegalArgumentException.class, () -> encoder.setLevel(10));
            assertThrows(IllegalArgumentException.class, () -> encoder.setStrategy(-1));
            assertThrows(IllegalArgumentException.class, () -> encoder.deflate(new byte[8], 0, 8, -1));
            assertThrows(IllegalArgumentException.class, () -> encoder.deflate(ByteBuffer.allocate(8), -1));
        } finally {
            encoder.close();
            decoder.close();
        }
        assertThrows(IllegalStateException.class, encoder::getTotalIn);
        assertThrows(IllegalStateException.class, decoder::getTotalOut);
    }

    @ParameterizedTest
    @ValueSource(ints = {0, 1, 2})
    void compressedStreamsPreserveSlicesAndRejectReset(int mode) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (Deflater encoder = new Deflater();
             DeflaterOutputStream out = switch (mode) {
                 case 0 -> new DeflaterOutputStream(bytes, encoder, 4);
                 case 1 -> new DeflaterOutputStream(bytes, encoder, true);
                 default -> new DeflaterOutputStream(bytes, encoder);
             }) {
            out.write(DATA, 1, 6);
        }
        try (Inflater decoder = new Inflater();
             InflaterInputStream in = new InflaterInputStream(new ByteArrayInputStream(bytes.toByteArray()), decoder)) {
            assertFalse(in.markSupported());
            in.mark(4);
            assertThrows(IOException.class, in::reset);
            assertEquals(1, in.available());
            byte[] result = new byte[8];
            assertEquals(6, in.read(result, 1, 6));
            assertEquals("234567", new String(result, 1, 6, UTF_8));
            assertEquals(-1, in.read());
            assertEquals(0, in.available());
            in.close();
            assertThrows(IOException.class, in::read);
        }
    }

    @ParameterizedTest
    @ValueSource(booleans = {true, false})
    void gzipChecksTheTrailer(boolean sync) throws IOException {
        var bytes = new ByteArrayOutputStream();
        try (var out = sync ? new GZIPOutputStream(bytes, true) : new GZIPOutputStream(bytes, 8)) {
            out.write(DATA);
        }
        byte[] encoded = bytes.toByteArray();
        try (var in = new GZIPInputStream(new ByteArrayInputStream(encoded))) {
            byte[] result = new byte[DATA.length];
            assertEquals(DATA.length, in.read(result, 0, result.length));
            assertArrayEquals(DATA, result);
            assertEquals(-1, in.read());
        }
        encoded[encoded.length - 8] ^= 1;
        try (var in = new GZIPInputStream(new ByteArrayInputStream(encoded))) {
            assertThrows(ZipException.class, in::readAllBytes);
        }
    }

    @Test
    void zipSkipStopsAtEndOfEntry() throws IOException {
        var bytes = new ByteArrayOutputStream();
        try (var out = new ZipOutputStream(bytes)) {
            out.setMethod(ZipOutputStream.DEFLATED);
            out.putNextEntry(new ZipEntry("one"));
            out.write(DATA);
            out.putNextEntry(new ZipEntry("two"));
        }
        try (var in = new ZipInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            assertEquals("one".hashCode(), in.getNextEntry().hashCode());
            assertEquals(1, in.available());
            assertEquals(DATA.length, in.skip(100));
            assertEquals(0, in.available());
            assertEquals("two", in.getNextEntry().getName());
            in.close();
            assertThrows(IOException.class, in::getNextEntry);
        }
    }
}
