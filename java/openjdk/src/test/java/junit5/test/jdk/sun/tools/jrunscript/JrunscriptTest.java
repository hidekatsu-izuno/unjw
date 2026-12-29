import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.io.File;
import javax.tools.ToolProvider;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

import static org.junit.jupiter.api.Assertions.*;

@org.junit.jupiter.api.condition.EnabledIfSystemProperty(
        named = "unjw.reference", matches = "true",
        disabledReason = "Requires the JDK jrunscript executable")
class JrunscriptTest {
    private static final Path SRC = Path.of(System.getProperty("jdk.fixtures", "openjdk/src/test/resources/test/jdk"), "sun/tools/jrunscript");
    @TempDir Path classes;

    private String run(String input, String... options) throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "jrunscript").toString());
        if (input != null) {
            String cp = System.getProperty("surefire.test.class.path", System.getProperty("java.class.path"));
            boolean explicit = options.length >= 2 && (options[0].equals("-cp") || options[0].equals("-classpath"));
            String flag = explicit ? options[0] : "-classpath";
            if (explicit) cp = options[1] + File.pathSeparator + cp;
            command.addAll(List.of("-J-Djava.awt.headless=true", "-J-Duser.language=en", flag, cp, "-l", "nashorn"));
            command.addAll(List.of(options).subList(explicit ? 2 : 0, options.length));
        } else {
            command.addAll(List.of(options));
        }
        Process tool = new ProcessBuilder(command).redirectErrorStream(true).start();
        try (var stdin = tool.getOutputStream()) {
            if (input != null) stdin.write(input.getBytes(StandardCharsets.UTF_8));
        }
        String out = new String(tool.getInputStream().readAllBytes(), StandardCharsets.UTF_8)
                .replace("\r\n", "\n");
        if (input != null) assertEquals(0, tool.waitFor(), out);
        // On JDK 25 the launcher writes this banner to the same stream as the REPL prompts.
        String warning = "Warning: jrunscript is deprecated and will be removed in a future release.\n";
        return out.startsWith(warning) ? out.substring(warning.length()) : out;
    }

    @ParameterizedTest
    @ValueSource(strings = {"-?", "-help"})
    void printsUsage(String flag) throws Exception {
        assertFalse(run(null, flag).isBlank());
    }

    @Test
    void definesSystemProperty() throws Exception {
        assertTrue(run("println(sysProps['jrunscript.foo']);\n", "-Djrunscript.foo=bar").contains("bar"));
    }

    @Test
    void passesArgumentsToStandardInputScript() throws Exception {
        assertEquals("nashorn> 2:hello:world\nnashorn>", run("println(arguments.length+':'+arguments[0]+':'+arguments[1]);\n",
                "-f", "-", "hello", "world").strip());
    }

    @ParameterizedTest
    @ValueSource(strings = {"-cp", "-classpath"})
    void resolvesClasses(String flag) throws Exception {
        assertEquals(0, ToolProvider.getSystemJavaCompiler().run(null, null, null,
                "-d", classes.toString(), SRC.resolve("Hello.java").toString()));
        assertTrue(run("println(new Packages.Hello().string);\n", flag, classes.toString()).contains("hello"));
    }

    @Test
    void evaluatesExpression() throws Exception {
        assertEquals(Files.readString(SRC.resolve("dash-e.out")), run("", "-e", "println('hello')"));
    }

    @Test
    void evaluatesFile() throws Exception {
        assertEquals(Files.readString(SRC.resolve("dash-f.out")), run("", "-f", SRC.resolve("hello.js").toString()));
    }

    @Test
    void interactiveEvaluation() throws Exception {
        String input = """
                v = 2 + 5;
                v *= 5; v.doubleValue();
                v = v + " is the value";
                if (v != 0) { println('yes v != 0'); }
                java.lang.System.out.println('hello world from script');
                new java.lang.Runnable() { run: function() { println('I am runnable'); }}.run();
                """;
        assertEquals(Files.readString(SRC.resolve("repl.out")), run(input));
    }
}
