// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.IOException;
import java.net.URI;
import java.nio.ByteBuffer;
import java.nio.file.*;
import java.nio.file.spi.FileSystemProvider;
import java.util.Set;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static java.nio.file.StandardOpenOption.*;
import static org.junit.jupiter.api.Assertions.*;

class FileProviderTest {
    @TempDir Path directory;
    private final FileSystemProvider provider = FileSystems.getDefault().provider();

    @Test
    void directoriesAndFileIdentitiesSurviveMoves() throws IOException {
        Path folder = directory.resolve("nested");
        provider.createDirectory(folder);
        assertSame(directory.getFileSystem(), provider.getFileSystem(URI.create("file:///")));
        assertEquals(folder, provider.getPath(folder.toUri()));
        assertThrows(FileAlreadyExistsException.class, () -> provider.createDirectory(folder));
        Path source = folder.resolve("data.txt");
        try (var stream = provider.newOutputStream(source, CREATE_NEW, WRITE)) {
            stream.write(new byte[]{1, 2, 3});
        }
        assertTrue(provider.exists(source));
        assertFalse(provider.isHidden(source));
        assertEquals(provider.getFileStore(directory), provider.getFileStore(source));
        Path copy = folder.resolve("item.bak");
        provider.copy(source, copy);
        assertFalse(provider.isSameFile(source, copy));
        assertTrue(provider.isSameFile(source, folder.resolve("./data.txt")));
        assertThrows(FileAlreadyExistsException.class, () -> provider.copy(source, copy));
        Path moved = directory.resolve("moved");
        provider.move(copy, moved);
        assertFalse(provider.exists(copy));
        try (var stream = provider.newInputStream(moved)) {
            assertArrayEquals(new byte[]{1, 2, 3}, stream.readAllBytes());
        }
        try (var stream = provider.newDirectoryStream(folder, path -> path.toString().endsWith(".txt"))) {
            var entries = stream.iterator();
            assertEquals(source, entries.next());
            assertFalse(entries.hasNext());
        }
        assertThrows(DirectoryNotEmptyException.class, () -> provider.delete(folder));
        provider.delete(source);
        assertFalse(provider.deleteIfExists(source));
        assertTrue(provider.deleteIfExists(folder));
        assertThrows(NoSuchFileException.class, () -> provider.delete(folder));
    }

    @Test
    void channelsShareDataButKeepIndependentPositions() throws Exception {
        Path file = directory.resolve("data");
        try (var channel = provider.newFileChannel(file, Set.of(CREATE_NEW, WRITE))) {
            assertEquals(4, channel.write(ByteBuffer.wrap(new byte[]{1, 2, 3, 4})));
        }
        try (var channel = provider.newByteChannel(file, Set.of(READ));
             var async = provider.newAsynchronousFileChannel(file, Set.of(READ), null)) {
            var result = ByteBuffer.allocate(2);
            assertEquals(2, async.read(result, 1).get(5, TimeUnit.SECONDS));
            assertArrayEquals(new byte[]{2, 3}, result.array());
            assertEquals(0, channel.position());
            result.clear();
            assertEquals(2, channel.read(result));
            assertArrayEquals(new byte[]{1, 2}, result.array());
        }
    }

    @Test
    void hardAndSymbolicLinksHaveDifferentDeletionBehavior() throws IOException {
        Path original = Files.writeString(directory.resolve("source"), "text");
        Path hard = directory.resolve("hard");
        Path symbolic = directory.resolve("symbolic");
        provider.createLink(hard, original);
        provider.createSymbolicLink(symbolic, original.getFileName());
        assertEquals(original.getFileName(), provider.readSymbolicLink(symbolic));
        assertTrue(provider.isSameFile(symbolic, hard));
        provider.delete(original);
        assertEquals("text", Files.readString(hard));
        assertFalse(provider.exists(symbolic));
        assertTrue(provider.exists(symbolic, LinkOption.NOFOLLOW_LINKS));
    }
}
