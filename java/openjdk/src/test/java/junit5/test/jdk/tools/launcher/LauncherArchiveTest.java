import java.io.File;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.*;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static org.junit.jupiter.api.Assertions.*;

@org.junit.jupiter.api.condition.EnabledIfSystemProperty(
        named = "unjw.reference", matches = "true",
        disabledReason = "Requires the JDK java launcher and its classpath expansion")
class LauncherArchiveTest {
    @TempDir Path dir;

    private Path archive(boolean stored) throws Exception {
        var source = dir.resolve("PrintVersion.java");
        Files.writeString(source, """
            public class PrintVersion {
                public static void main(String[] args) { System.out.println(System.getProperty("java.version")); }
            }
            """);
        assertEquals(0, ToolProvider.getSystemJavaCompiler().run(null, null, null, source.toString()));
        var file = dir.resolve("version.jar");
        var manifest = new Manifest();
        manifest.getMainAttributes().put(Attributes.Name.MANIFEST_VERSION, "1.0");
        manifest.getMainAttributes().put(Attributes.Name.MAIN_CLASS, "PrintVersion");
        try (var jar = new JarOutputStream(Files.newOutputStream(file), manifest)) {
            var entry = new JarEntry("PrintVersion.class");
            var bytes = Files.readAllBytes(dir.resolve(entry.getName()));
            if (stored) {
                var checksum = new java.util.zip.CRC32();
                checksum.update(bytes);
                entry.setCrc(checksum.getValue());
                entry.setSize(bytes.length);
                entry.setMethod(JarEntry.STORED);
            }
            jar.putNextEntry(entry);
            jar.write(bytes);
        }
        Files.delete(dir.resolve("PrintVersion.class"));
        return file;
    }

    private void check(String... args) throws Exception {
        var command = new ArrayList<>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString()));
        command.addAll(List.of(args));
        var child = new ProcessBuilder(command).directory(dir.toFile()).redirectErrorStream(true).start();
        try (var reader = child.inputReader()) {
            var lines = reader.lines().toList();
            assertEquals(0, child.waitFor(), lines::toString);
            assertTrue(lines.contains(System.getProperty("java.version")), lines::toString);
        }
    }

    @ParameterizedTest
    @ValueSource(strings = {"-cp", "-classpath", "--class-path", "--class-path="})
    void wildcard(String option) throws Exception {
        archive(false);
        String path = "." + File.pathSeparator + "*";
        if (option.endsWith("=")) check(option + path, "PrintVersion");
        else check(option, path, "PrintVersion");
    }

    @ParameterizedTest
    @ValueSource(booleans = {false, true})
    void selectsRuntimeFromExecutableArchive(boolean stored) throws Exception {
        Path jar = archive(stored);
        check("-jar", jar.toString());
        var prefixed = dir.resolve("prefixed.jar");
        try (var output = Files.newOutputStream(prefixed)) {
            output.write(new byte[43]);
            Files.copy(jar, output);
        }
        check("-jar", prefixed.toString());
    }
}
