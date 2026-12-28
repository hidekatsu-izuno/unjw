import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Random;
import java.util.zip.*;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

import static org.junit.jupiter.api.Assertions.*;

class LargeZipTest {
    @TempDir Path work;

    private long write(OutputStream out, long size, boolean mixed, int seed) throws Exception {
        var data = new byte[16384];
        var random = new Random(seed);
        var checksum = new CRC32();
        for (long left = size; left > 0; ) {
            int n = (int) Math.min(left, data.length);
            if (mixed) {
                random.nextBytes(data);
                java.util.Arrays.fill(data, 0, n / 10, (byte) 0);
            }
            data[n - 1] = (byte) seed;
            checksum.update(data, 0, n);
            out.write(data, 0, n);
            left -= n;
        }
        return checksum.getValue();
    }

    @ParameterizedTest
    @CsvSource({"false, false, 5", "true, false, 3", "false, true, 3"})
    void roundTrip(boolean stored, boolean mixed, int entries) throws Exception {
        long large = Long.getLong("large.zip.size", 9986L);
        Path archive = work.resolve("archive.zip");
        long[] checksums = new long[entries];
        try (var zip = new ZipOutputStream(Files.newOutputStream(archive))) {
            for (int i = 0; i < entries; i++) {
                var entry = new ZipEntry("file" + i);
                long size = i % 2 == 0 ? 42 : large;
                if (stored) {
                    entry.setMethod(ZipEntry.STORED);
                    entry.setSize(size);
                    entry.setCrc(write(OutputStream.nullOutputStream(), size, mixed, i));
                }
                zip.putNextEntry(entry);
                checksums[i] = write(zip, size, mixed, i);
                zip.closeEntry();
            }
        }
        try (var zip = new ZipFile(archive.toFile())) {
            assertEquals(entries, zip.size());
            for (int i = 0; i < entries; i++) {
                var entry = zip.getEntry("file" + i);
                var checksum = new CRC32();
                try (var stream = new CheckedInputStream(zip.getInputStream(entry), checksum)) {
                    assertEquals(i % 2 == 0 ? 42 : large, stream.transferTo(OutputStream.nullOutputStream()));
                }
                assertEquals(checksums[i], checksum.getValue());
            }
        }
    }
}
