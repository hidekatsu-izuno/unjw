import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import javax.script.ScriptEngineManager;
import javax.tools.ToolProvider;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

import static org.junit.jupiter.api.Assertions.*;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

class JrunscriptTest {
    private static final Path SRC = Path.of("openjdk/src/test/resources/test/jdk/sun/tools/jrunscript");
    @TempDir Path classes;

    private String run(String input, String... options) throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "jrunscript").toString());
        if (input != null) {
            assumeTrue(new ScriptEngineManager().getEngineByName("nashorn") != null,
                    "Requires the Nashorn script engine");
            command.addAll(List.of("-J-Djava.awt.headless=true",
                    "-J-Dnashorn.args.prepend=--no-deprecation-warning", "-l", "nashorn"));
        }
        command.addAll(List.of(options));
        Process tool = new ProcessBuilder(command).redirectErrorStream(true).start();
        try (var stdin = tool.getOutputStream()) {
            if (input != null) stdin.write(input.getBytes(StandardCharsets.UTF_8));
        }
        String out = new String(tool.getInputStream().readAllBytes(), StandardCharsets.UTF_8)
                .replace("\r\n", "\n");
        if (input != null) assertEquals(0, tool.waitFor(), out);
        return out;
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
        assertEquals("2:hello:world", run("println(arguments.length+':'+arguments[0]+':'+arguments[1]);\n",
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
