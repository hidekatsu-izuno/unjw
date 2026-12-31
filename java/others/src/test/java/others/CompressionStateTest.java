// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.zip.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CompressionStateTest {
    private static final class Reader extends GZIPInputStream {
        int fills;
        Reader(byte[] bytes) throws IOException {
            super(new ByteArrayInputStream(bytes), 7);
        }
        @Override protected void fill() throws IOException {
            super.fill();
            assertTrue(len > 0 && len <= buf.length);
            assertEquals(len, inf.getRemaining());
            fills++;
        }
        long checksum() { return crc.getValue(); }
        boolean ended() { return eos; }
    }

    private byte[] compress(byte[] bytes) throws IOException {
        var target = new ByteArrayOutputStream();
        try (var writer = new GZIPOutputStream(target)) {
            writer.write(bytes);
        }
        return target.toByteArray();
    }

    @Test void runningChecksumTracksOnlyDecodedBytes() throws IOException {
        byte[] data = new byte[1024];
        for (int i = 0; i < data.length; i++) data[i] = (byte) i;
        try (var input = new Reader(compress(data))) {
            var expected = new CRC32();
            expected.update(data, 0, 19);
            assertArrayEquals(java.util.Arrays.copyOf(data, 19), input.readNBytes(19));
            assertEquals(expected.getValue(), input.checksum());
            assertFalse(input.ended());
            expected.update(data, 19, data.length - 19);
            assertEquals(data.length - 19, input.readNBytes(data.length - 19).length);
            assertEquals(expected.getValue(), input.checksum());
            assertEquals(-1, input.read());
            assertTrue(input.ended());
            assertTrue(input.fills > 1);
        }
    }

    @Test void corruptTrailerDoesNotSignalCleanEnd() throws IOException {
        byte[] encoded = compress(new byte[]{3, 7, 9});
        encoded[encoded.length - 8] ^= 1;
        try (var input = new Reader(encoded)) {
            assertThrows(ZipException.class, input::readAllBytes);
            assertFalse(input.ended());
        }
    }

    @Test void entryFactoryCanAttachApplicationMetadataWithoutChangingPayload() throws IOException {
        var bytes = new ByteArrayOutputStream();
        try (var out = new ZipOutputStream(bytes)) {
            out.putNextEntry(new ZipEntry("item.txt"));
            out.write(42);
        }
        try (var in = new ZipInputStream(new ByteArrayInputStream(bytes.toByteArray())) {
            @Override protected ZipEntry createZipEntry(String name) {
                var entry = super.createZipEntry(name);
                entry.setComment("read:" + name);
                return entry;
            }
        }) {
            assertEquals("read:item.txt", in.getNextEntry().getComment());
            assertEquals(42, in.read());
            assertEquals(-1, in.read());
            assertNull(in.getNextEntry());
        }
    }
}
