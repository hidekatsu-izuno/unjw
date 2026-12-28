import java.net.URI;
import java.nio.channels.ClosedChannelException;
import java.nio.channels.SeekableByteChannel;
import java.nio.file.*;
import java.nio.file.spi.FileSystemProvider;
import java.util.Collections;
import java.util.zip.ZipException;

public class CoreLibraryZipFsProbe {
    static URI archive(String name) {
        return URI.create("jar:" + Paths.get(name).toUri());
    }

    static void reject(String name, FileSystemProvider provider) throws Exception {
        URI uri = archive(name);
        try (FileSystem fs = provider == null
                ? FileSystems.newFileSystem(uri, Collections.emptyMap())
                : provider.newFileSystem(uri, Collections.emptyMap())) {
            throw new AssertionError("opened " + name);
        } catch (ZipException expected) {
            // A matching scheme must preserve the archive error.
        }
    }

    public static void main(String[] args) throws Exception {
        try {
            FileSystems.newFileSystem(URI.create("unjw-test:/"), Collections.emptyMap());
            throw new AssertionError("unsupported");
        } catch (UnsupportedOperationException expected) {
            // The matching provider's exception must propagate.
        }
        FileSystemProvider jar = null;
        for (FileSystemProvider p : FileSystemProvider.installedProviders()) {
            if (p.getScheme().equals("jar")) jar = p;
        }
        if (jar == null) throw new AssertionError("jar provider");
        for (String name : new String[]{"bad.custom", "bad.zip", "length.zip"}) {
            reject(name, jar);
            reject(name, null);
        }
        try (FileSystem fs = FileSystems.newFileSystem(archive("control.zip"), Collections.emptyMap());
             SeekableByteChannel channel = Files.newByteChannel(fs.getPath("/item"))) {
            if (!channel.isOpen() || channel.size() != 3) throw new AssertionError("valid ZIP64");
            fs.close();
            if (channel.isOpen()) throw new AssertionError("still open");
            try {
                channel.size();
                throw new AssertionError("size after close");
            } catch (ClosedChannelException expected) {}
        }
    }
}
