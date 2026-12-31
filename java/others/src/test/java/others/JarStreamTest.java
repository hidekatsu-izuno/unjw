// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.file.*;
import java.util.jar.*;
import java.util.zip.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class JarStreamTest {
    private byte[] archive() throws IOException {
        var manifest = new Manifest();
        manifest.getMainAttributes().put(Attributes.Name.MANIFEST_VERSION, "1.0");
        var metadata = new Attributes();
        metadata.putValue("X-Label", "first");
        manifest.getEntries().put("data", metadata);
        var bytes = new ByteArrayOutputStream();
        try (var jar = new JarOutputStream(bytes, manifest)) {
            jar.putNextEntry(new JarEntry("data"));
            jar.write(new byte[]{11, 22, 33});
            jar.putNextEntry(new JarEntry("empty"));
        }
        metadata.clear();
        assertTrue(metadata.isEmpty());
        return bytes.toByteArray();
    }

    @Test void fileConstructorsExposeTheSamePerEntryManifest(@TempDir Path dir) throws IOException {
        File file = Files.write(dir.resolve("two.jar"), archive()).toFile();
        try (var byName = new JarFile(file.getPath(), false);
             var verified = new JarFile(file, true);
             var readOnly = new JarFile(file, false, ZipFile.OPEN_READ)) {
            for (var jar : new JarFile[]{byName, verified, readOnly}) {
                var entry = jar.getJarEntry("data");
                assertEquals("first", entry.getAttributes().getValue("X-Label"));
                assertNull(jar.getJarEntry("empty").getAttributes());
                assertEquals(3, entry.getSize());
                assertEquals(0, jar.getEntry("empty").getSize());
            }
        }
    }

    static class Entries extends JarInputStream {
        Entries(byte[] bytes) throws IOException { super(new ByteArrayInputStream(bytes), false); }
        protected ZipEntry createZipEntry(String name) { return super.createZipEntry(name); }
    }

    @Test void manifestIsConsumedBeforeTheFirstEntryAndReadsRespectBothBounds() throws IOException {
        JarInputStream jar = new Entries(archive());
        byte[] buffer = {1, 2, 3, 4, 5};
        try (jar) {
            var entry = assertInstanceOf(JarEntry.class, jar.getNextEntry());
            assertEquals("data", entry.getName());
            assertEquals("first", entry.getAttributes().getValue("X-Label"));
            int count = 0;
            while (count < 3) {
                int n = jar.read(buffer, 1 + count, 3 - count);
                assertTrue(n > 0);
                count += n;
            }
            assertArrayEquals(new byte[]{1, 11, 22, 33, 5}, buffer);
            assertEquals(-1, jar.read(buffer, 0, 1));
            assertEquals("empty", jar.getNextEntry().getName());
            assertEquals(-1, jar.read(buffer, 0, 1));
            assertNull(jar.getNextEntry());
        }
        assertThrows(IOException.class, jar::getNextEntry);
    }

    static class Compressor extends DeflaterOutputStream {
        int calls;
        Compressor(OutputStream output) { super(output); }
        protected void deflate() throws IOException {
            calls++;
            super.deflate();
        }
    }

    @Test void closeDrainsPendingDataAndRepeatedCloseDoesNotAppendBytes() throws IOException {
        var out = new ByteArrayOutputStream();
        var compressor = new Compressor(out);
        byte[] input = archive();
        try (compressor) { compressor.write(input); }
        assertTrue(compressor.calls > 0);
        int size = out.size();
        compressor.close();
        assertEquals(size, out.size());
        try (var stream = new InflaterInputStream(new ByteArrayInputStream(out.toByteArray()))) {
            assertArrayEquals(input, stream.readAllBytes());
        }
    }
}
