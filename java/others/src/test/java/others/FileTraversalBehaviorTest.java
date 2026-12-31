// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.ByteBuffer;
import java.nio.channels.ByteChannel;
import java.nio.file.*;
import java.nio.file.attribute.*;
import java.nio.file.spi.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

class FileTraversalBehaviorTest {
    @TempDir Path directory;

    static class Visitor extends SimpleFileVisitor<Path> {
        final List<Path> files = new ArrayList<>();
        Visitor() { super(); }
        public FileVisitResult visitFile(Path path, BasicFileAttributes attributes) {
            files.add(path);
            return FileVisitResult.CONTINUE;
        }
        public FileVisitResult visitFileFailed(Path path, IOException error) throws IOException {
            return super.visitFileFailed(path, error);
        }
        public FileVisitResult postVisitDirectory(Path path, IOException error) throws IOException {
            return super.postVisitDirectory(path, error);
        }
    }

    @Test void traversalPropagatesMissingFilesAndDirectoryFailures() throws Exception {
        var visitor = new Visitor();
        var missing = directory.resolve("missing");
        var failure = assertThrows(NoSuchFileException.class, () -> Files.walkFileTree(missing, visitor));
        assertEquals(missing.toString(), failure.getFile());
        var error = new IOException("iteration failed");
        assertSame(error, assertThrows(IOException.class, () -> visitor.postVisitDirectory(directory, error)));
        var file = Files.createFile(missing);
        Files.walkFileTree(directory, visitor);
        assertEquals(List.of(file), visitor.files);
    }

    static class PrefixDetector extends FileTypeDetector {
        PrefixDetector() { super(); }
        public String probeContentType(Path path) throws IOException {
            try (var input = Files.newInputStream(path)) {
                return Arrays.equals(input.readNBytes(4), new byte[]{80, 75, 3, 4}) ? "application/zip" : null;
            }
        }
    }

    @Test void filterSelectsTheArchiveByItsContentsBeforeReopening() throws Exception {
        var archive = directory.resolve("data.bin");
        var zip = FileSystemProvider.installedProviders().stream().filter(p -> p.getScheme().equals("jar"))
                .findFirst().orElseThrow();
        try (var fs = zip.newFileSystem(archive, Map.of("create", "true"))) {
            Files.writeString(fs.getPath("entry"), "stored");
        }
        Files.writeString(directory.resolve("other.zip"), "PK");
        FileTypeDetector detector = new PrefixDetector();
        DirectoryStream.Filter<Path> signature = p -> "application/zip".equals(detector.probeContentType(p));
        try (var selected = Files.newDirectoryStream(directory, p -> Files.isRegularFile(p) && signature.accept(p))) {
            var entries = selected.iterator();
            try (var reopened = zip.newFileSystem(entries.next(), Map.of())) {
                assertEquals("stored", Files.readString(reopened.getPath("entry")));
            }
            assertFalse(entries.hasNext());
        }
    }

    @Test void selectedOptionsPreserveSourceAndReplaceOnlyDestination() throws Exception {
        var source = Files.writeString(directory.resolve("a"), "alpha");
        var target = Files.writeString(directory.resolve("b"), "beta");
        var view = observed(FileAttributeView.class, Files.getFileAttributeView(source, BasicFileAttributeView.class));
        assertEquals("basic", view.name());
        assertThrows(FileAlreadyExistsException.class, () -> Files.copy(source, target));
        Files.copy(source, target, observed(CopyOption.class, StandardCopyOption.REPLACE_EXISTING));
        try (var file = Files.newByteChannel(target, observed(OpenOption.class, StandardOpenOption.WRITE))) {
            var writer = observed(ByteChannel.class, file);
            assertEquals(1, writer.write(ByteBuffer.wrap(new byte[]{65})));
        }
        assertEquals("Alpha", Files.readString(target));
        assertEquals("alpha", Files.readString(source));
    }

    static class Principals extends UserPrincipalLookupService {
        Principals() { super(); }
        public UserPrincipal lookupPrincipalByName(String name) throws IOException {
            if (name.equals("reader")) return () -> name;
            throw new UserPrincipalNotFoundException(name);
        }
        public GroupPrincipal lookupPrincipalByGroupName(String name) throws IOException {
            if (name.equals("reviewers")) return () -> name;
            throw new UserPrincipalNotFoundException(name);
        }
    }

    @Test void aclTextIncludesPrincipalPermissionInheritanceAndDecision() throws Exception {
        var service = new Principals();
        var user = observed(UserPrincipal.class, service.lookupPrincipalByName("reader"));
        var group = observed(GroupPrincipal.class, service.lookupPrincipalByGroupName("reviewers"));
        var entry = AclEntry.newBuilder().setPrincipal(user).setPermissions(AclEntryPermission.READ_DATA)
                .setType(AclEntryType.ALLOW).build();
        assertEquals("reader:READ_DATA:ALLOW", entry.toString());
        var inherited = AclEntry.newBuilder(entry).setPrincipal(group).setFlags(AclEntryFlag.FILE_INHERIT)
                .setType(AclEntryType.DENY).build();
        assertEquals("reviewers:READ_DATA:FILE_INHERIT:DENY", inherited.toString());
        assertThrows(UserPrincipalNotFoundException.class, () -> service.lookupPrincipalByName("reviewers"));
    }
}
