import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.zip.ZipFile;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

import static org.junit.jupiter.api.Assertions.*;

class LangtoolsDistributionTest {
    private static final Path TEST = Path.of("openjdk/src/test/resources/make/langtools/test").toAbsolutePath();
    private static final Path DIST = Path.of(System.getProperty("langtools.dist",
            TEST.resolve("../../dist").toString())).toAbsolutePath();
    private static final String JAVA = System.getProperty("langtools.java", "java");
    @TempDir Path tmp;

    private List<String> files(Path root) throws Exception {
        try (var files = Files.walk(root)) {
            return files.filter(Files::isRegularFile).map(p -> "./" + root.relativize(p))
                    .sorted().toList();
        }
    }

    @Test
    void distributionContents() throws Exception {
        assertEquals(Files.readAllLines(TEST.resolve("contents.gold.txt")), files(DIST));
    }

    @ParameterizedTest
    @ValueSource(strings = {"classes", "src"})
    void archiveContents(String kind) throws Exception {
        boolean src = kind.equals("src");
        String suffix = src ? ".java" : ".class";
        try (ZipFile zip = new ZipFile(DIST.resolve(src ? "lib/src.zip" : "lib/classes.jar").toFile())) {
            var selected = zip.stream().filter(e -> !e.isDirectory()).map(e -> e.getName())
                    .filter(n -> !src || !n.contains("-"))
                    .filter(n -> n.endsWith("Main" + suffix) || n.contains("resources") || !n.endsWith(suffix))
                    .distinct().sorted().toList();
            assertEquals(Files.readAllLines(TEST.resolve("lib/" + kind + ".gold.txt")), selected);
        }
    }

    private List<String> execute(List<String> args) throws Exception {
        Process tool = new ProcessBuilder(args).directory(tmp.toFile()).redirectErrorStream(true).start();
        try (var reader = tool.inputReader()) {
            var lines = reader.lines().toList();
            assertEquals(0, tool.waitFor(), lines::toString);
            return lines;
        }
    }

    private List<String> command(String mode, String tool) {
        if (mode.equals("bootstrap")) {
            return new ArrayList<>(List.of(DIST.resolve("bootstrap/bin/" + tool).toString()));
        }
        String pkg = tool.equals("javap") ? "sun" : "com.sun";
        return new ArrayList<>(List.of(JAVA, "-Xbootclasspath/p:" + DIST.resolve("lib/classes.jar"),
                pkg + ".tools." + tool + ".Main"));
    }

    @ParameterizedTest
    @ValueSource(strings = {"bootstrap", "lib"})
    void compileAndExecute(String mode) throws Exception {
        var cmd = command(mode, "javac");
        cmd.addAll(List.of("-d", ".", TEST.resolve("HelloWorld.java").toString()));
        execute(cmd);
        assertEquals(List.of("Hello World!"), execute(List.of(JAVA, "-classpath", ".", "HelloWorld")));
    }

    @ParameterizedTest
    @ValueSource(strings = {"bootstrap", "lib"})
    void documentation(String mode) throws Exception {
        var cmd = command(mode, "javadoc");
        cmd.addAll(List.of("-d", "doc", TEST.resolve("HelloWorld.java").toString()));
        execute(cmd);
        assertEquals(Files.readAllLines(TEST.resolve("HelloWorld.javadoc.gold.txt")), files(tmp.resolve("doc")));
    }

    @Test
    void disassemble() throws Exception {
        var compiler = command("lib", "javac");
        compiler.addAll(List.of("-d", ".", TEST.resolve("HelloWorld.java").toString()));
        execute(compiler);
        var cmd = command("lib", "javap");
        cmd.addAll(List.of("-classpath", ".", "HelloWorld"));
        assertEquals(Files.readAllLines(TEST.resolve("HelloWorld.javap.gold.txt")), execute(cmd));
    }
}
