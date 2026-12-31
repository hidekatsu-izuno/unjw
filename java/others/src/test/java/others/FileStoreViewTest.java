// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.URI;
import java.nio.channels.SeekableByteChannel;
import java.nio.file.*;
import java.nio.file.attribute.*;
import java.nio.file.spi.FileSystemProvider;
import java.util.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class FileStoreViewTest {
    static class PathsView extends FileSystem {
        final FileSystem delegate;
        PathsView(FileSystem delegate) { super(); this.delegate = delegate; }
        public FileSystemProvider provider() { return delegate.provider(); }
        public void close() throws IOException { delegate.close(); }
        public boolean isOpen() { return delegate.isOpen(); }
        public boolean isReadOnly() { return delegate.isReadOnly(); }
        public String getSeparator() { return delegate.getSeparator(); }
        public Iterable<Path> getRootDirectories() { return delegate.getRootDirectories(); }
        public Iterable<FileStore> getFileStores() { return delegate.getFileStores(); }
        public Set<String> supportedFileAttributeViews() { return delegate.supportedFileAttributeViews(); }
        public Path getPath(String first, String... more) { return delegate.getPath(first, more); }
        public PathMatcher getPathMatcher(String syntaxAndPattern) {
            return delegate.getPathMatcher(syntaxAndPattern);
        }
        public UserPrincipalLookupService getUserPrincipalLookupService() {
            return delegate.getUserPrincipalLookupService();
        }
        public WatchService newWatchService() throws IOException { return delegate.newWatchService(); }
    }

    static class Provider extends FileSystemProvider {
        final FileSystemProvider delegate;
        Provider(FileSystemProvider delegate) { super(); this.delegate = delegate; }
        public String getScheme() { return delegate.getScheme(); }
        public FileSystem newFileSystem(URI uri, Map<String,?> env) throws IOException {
            return delegate.newFileSystem(uri, env);
        }
        public FileSystem getFileSystem(URI uri) { return delegate.getFileSystem(uri); }
        public Path getPath(URI uri) { return delegate.getPath(uri); }
        public SeekableByteChannel newByteChannel(Path path, Set<? extends OpenOption> options, FileAttribute<?>... attrs)
                throws IOException {
            return delegate.newByteChannel(path, options, attrs);
        }
        public DirectoryStream<Path> newDirectoryStream(Path dir, DirectoryStream.Filter<? super Path> filter)
                throws IOException {
            return delegate.newDirectoryStream(dir, filter);
        }
        public void createDirectory(Path dir, FileAttribute<?>... attrs) throws IOException {
            delegate.createDirectory(dir, attrs);
        }
        public void delete(Path path) throws IOException { delegate.delete(path); }
        public void copy(Path source, Path target, CopyOption... options) throws IOException {
            delegate.copy(source, target, options);
        }
        public void move(Path source, Path target, CopyOption... options) throws IOException {
            delegate.move(source, target, options);
        }
        public boolean isSameFile(Path path, Path path2) throws IOException {
            return delegate.isSameFile(path, path2);
        }
        public boolean isHidden(Path path) throws IOException { return delegate.isHidden(path); }
        public FileStore getFileStore(Path path) throws IOException { return delegate.getFileStore(path); }
        public void checkAccess(Path path, AccessMode... modes) throws IOException {
            delegate.checkAccess(path, modes);
        }
        public <V extends FileAttributeView> V getFileAttributeView(Path path, Class<V> type, LinkOption... options) {
            return delegate.getFileAttributeView(path, type, options);
        }
        public <A extends BasicFileAttributes> A readAttributes(Path path, Class<A> type, LinkOption... options)
                throws IOException {
            return delegate.readAttributes(path, type, options);
        }
        public Map<String,Object> readAttributes(Path path, String attributes, LinkOption... options)
                throws IOException {
            return delegate.readAttributes(path, attributes, options);
        }
        public void setAttribute(Path path, String attribute, Object value, LinkOption... options)
                throws IOException {
            delegate.setAttribute(path, attribute, value, options);
        }
    }

    static class Store extends FileStore {
        final FileStore delegate;
        Store(FileStore delegate) { super(); this.delegate = delegate; }
        public String name() { return delegate.name(); }
        public String type() { return delegate.type(); }
        public boolean isReadOnly() { return delegate.isReadOnly(); }
        public long getTotalSpace() throws IOException { return delegate.getTotalSpace(); }
        public long getUsableSpace() throws IOException { return delegate.getUsableSpace(); }
        public long getUnallocatedSpace() throws IOException { return delegate.getUnallocatedSpace(); }
        public Object getAttribute(String attribute) throws IOException {
            return delegate.getAttribute(attribute);
        }
        public boolean supportsFileAttributeView(Class<? extends FileAttributeView> type) {
            return delegate.supportsFileAttributeView(type);
        }
        public boolean supportsFileAttributeView(String name) { return delegate.supportsFileAttributeView(name); }
        public <V extends FileStoreAttributeView> V getFileStoreAttributeView(Class<V> type) {
            return type == Capacity.class ? type.cast(new Capacity(delegate)) : delegate.getFileStoreAttributeView(type);
        }
    }

    record Capacity(FileStore store) implements FileStoreAttributeView {
        public String name() { return "capacity"; }
        long total() throws IOException { return store.getTotalSpace(); }
    }
    interface Unsupported extends FileStoreAttributeView {}

    @Test void customViewReadsCapacityAndUnknownViewsAreAbsent(@TempDir Path dir) throws Exception {
        FileStore store = new Store(Files.getFileStore(dir));
        var capacity = InvocationEvidence.observed(FileStoreAttributeView.class,
                store.getFileStoreAttributeView(Capacity.class));
        assertEquals("capacity", capacity.name());
        assertEquals(store.getTotalSpace(), ((Capacity) capacity).total());
        assertTrue(store.getTotalSpace() > 0);
        assertNull(store.getFileStoreAttributeView(Unsupported.class));
    }

    @Test void providerDefaultsOpenStreamsAndPropagateMissingFileSemantics(@TempDir Path dir) throws Exception {
        var fs = new PathsView(dir.getFileSystem());
        var provider = new Provider(fs.provider());
        var path = fs.getPath(dir.toString(), "sample.dat");
        assertFalse(provider.deleteIfExists(path));
        try (var output = provider.newOutputStream(path)) { output.write(new byte[]{9, 8, 7}); }
        assertEquals(3, provider.readAttributes(path, BasicFileAttributes.class).size());
        try (var input = provider.newInputStream(path)) { assertArrayEquals(new byte[]{9, 8, 7}, input.readAllBytes()); }
        assertTrue(fs.getPathMatcher("glob:*.dat").matches(path.getFileName()));
        assertTrue(provider.deleteIfExists(path));
        assertThrows(NoSuchFileException.class, () -> provider.newInputStream(path));
    }
}
