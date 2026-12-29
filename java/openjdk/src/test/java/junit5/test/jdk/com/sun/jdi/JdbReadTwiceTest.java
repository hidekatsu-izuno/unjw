import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static org.junit.jupiter.api.Assertions.*;

@org.junit.jupiter.api.condition.EnabledIfSystemProperty(
        named = "unjw.reference", matches = "true",
        disabledReason = "Requires the JDK jdb debugger")
class JdbReadTwiceTest {
    @TempDir Path home;

    private List<String> start(Path here) throws Exception {
        Process debugger = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "jdb").toString(),
                "-J-Duser.home=" + home, "-J-Duser.language=en", "-J-Duser.country=US")
                .directory(here.toFile()).redirectErrorStream(true).start();
        try (var writer = debugger.outputWriter()) {
            writer.write("quit\n");
        }
        try (var reader = debugger.inputReader()) {
            var lines = reader.lines().toList();
            assertEquals(0, debugger.waitFor(), lines::toString);
            return lines;
        }
    }

    @ParameterizedTest
    @ValueSource(strings = {"jdb.ini", ".jdbrc"})
    void readsOnceWhenHomeIsWorkingDirectory(String file) throws Exception {
        Path config = Files.createFile(home.resolve(file));
        var lines = start(home);
        assertEquals(1, lines.stream().filter(l -> l.contains("from " + config)).count(), lines::toString);
    }

    @Test
    void homeAndLocalInitializationAreIndependent() throws Exception {
        Path here = Files.createDirectory(home.resolve("work"));
        Path ini = Files.createFile(home.resolve("jdb.ini"));
        Path rc = Files.createFile(here.resolve(".jdbrc"));
        var lines = start(here);
        for (Path file : List.of(ini, rc))
            assertEquals(1, lines.stream().filter(l -> l.contains("from " + file)).count(), lines::toString);
    }

    @Test
    void readCommandAndDirectoryError() throws Exception {
        Path here = Files.createDirectory(home.resolve("work"));
        Path script = Files.createFile(here.resolve("commands"));
        Files.writeString(here.resolve("jdb.ini"), "read " + script + "\n");
        assertTrue(start(here).stream().anyMatch(l -> l.contains("from " + script)));
        Files.delete(script);
        Files.createDirectory(script);
        assertTrue(start(here).stream().anyMatch(l -> l.contains("open: " + script)));
    }
}
