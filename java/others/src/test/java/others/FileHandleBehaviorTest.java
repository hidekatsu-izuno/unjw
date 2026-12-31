// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.ByteBuffer;
import java.nio.file.*;
import java.nio.file.attribute.*;
import java.time.Instant;
import java.util.*;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static java.nio.file.StandardWatchEventKinds.*;
import static org.junit.jupiter.api.Assertions.*;

class FileHandleBehaviorTest {
    @TempDir Path root;

    @Test void directoryRelativeOperationsContinueAfterDirectoryRename() throws Exception {
        Path first = Files.createDirectory(root.resolve("first"));
        Path renamed = root.resolve("renamed");
        Path entry = Path.of("item");
        try (DirectoryStream<Path> stream = Files.newDirectoryStream(root)) {
            assertInstanceOf(SecureDirectoryStream.class, stream);
            var directory = (SecureDirectoryStream<Path>) stream;
            try (var child = directory.newDirectoryStream(first.getFileName(), LinkOption.NOFOLLOW_LINKS)) {
                directory.move(first.getFileName(), directory, renamed.getFileName());
                assertFalse(Files.exists(first));
                try (var file = child.newByteChannel(entry, Set.of(StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE))) {
                    file.write(ByteBuffer.wrap(new byte[]{1, 2, 3}));
                }
                AttributeView view = child.getFileAttributeView(BasicFileAttributeView.class);
                assertEquals("basic", view.name());
                var attrs = child.getFileAttributeView(entry, BasicFileAttributeView.class).readAttributes();
                assertEquals(3, attrs.size());
                assertFalse(attrs.isOther());
                assertArrayEquals(new byte[]{1, 2, 3}, Files.readAllBytes(renamed.resolve(entry)));
                child.move(entry, directory, entry);
                assertThrows(NoSuchFileException.class, () -> child.deleteFile(entry));
                directory.deleteFile(entry);
            }
            directory.deleteDirectory(renamed.getFileName());
            assertFalse(Files.exists(renamed));
        }
    }

    @Test void registeringAgainReplacesTheEventMaskOnTheSameKey() throws Exception {
        Watchable directory = root;
        try (var watcher = root.getFileSystem().newWatchService()) {
            var key = directory.register(watcher, ENTRY_CREATE);
            var replacement = directory.register(watcher, new WatchEvent.Kind<?>[]{ENTRY_DELETE},
                    new WatchEvent.Modifier[0]);
            assertSame(key, replacement);
            var file = Files.createFile(root.resolve("gone"));
            Files.delete(file);
            assertSame(key, watcher.poll(5, TimeUnit.SECONDS));
            var events = key.pollEvents();
            assertEquals(1, events.size());
            assertEquals(ENTRY_DELETE, events.getFirst().kind());
            assertEquals(file.getFileName(), events.getFirst().context());
            key.cancel();
            assertFalse(key.reset());
        }
    }

    @Test void visitorPropagatesFailuresAndSkipsExcludedSubtrees() throws Exception {
        class Visitor extends SimpleFileVisitor<Path> {
            final List<String> files = new ArrayList<>();
            @Override public FileVisitResult preVisitDirectory(Path path, BasicFileAttributes attrs) throws IOException {
                return path.endsWith("excluded") ? FileVisitResult.SKIP_SUBTREE : super.preVisitDirectory(path, attrs);
            }
            @Override public FileVisitResult visitFile(Path path, BasicFileAttributes attrs) throws IOException {
                files.add(path.getFileName().toString());
                return super.visitFile(path, attrs);
            }
        }
        Files.createFile(Files.createDirectory(root.resolve("excluded")).resolve("private"));
        var included = Files.createFile(root.resolve("included"));
        var collector = new Visitor();
        Files.walkFileTree(root, collector);
        assertEquals(List.of("included"), collector.files);
        FileVisitor<Path> visitor = new SimpleFileVisitor<>() {};
        var denied = new AccessDeniedException("denied");
        var attrs = Files.readAttributes(included, BasicFileAttributes.class);
        assertEquals(FileVisitResult.CONTINUE, visitor.preVisitDirectory(root,
                Files.readAttributes(root, BasicFileAttributes.class)));
        assertEquals(FileVisitResult.CONTINUE, visitor.visitFile(included, attrs));
        assertSame(denied, assertThrows(IOException.class, () -> visitor.visitFileFailed(included, denied)));
        assertSame(denied, assertThrows(IOException.class, () -> visitor.postVisitDirectory(root, denied)));
    }

    @Test void equivalentTimesHaveStableFormattingAndHashCodes() throws Exception {
        var time = FileTime.fromMillis(1234);
        assertEquals("1970-01-01T00:00:01.234Z", time.toString());
        assertEquals(time.hashCode(), FileTime.from(Instant.ofEpochMilli(1234)).hashCode());
        var file = Files.createFile(root.resolve("sample"));
        Files.setLastModifiedTime(file, time);
        assertEquals(time, Files.getLastModifiedTime(file));
        assertTrue(Files.getFileStore(file).getBlockSize() > 0);
    }
}
