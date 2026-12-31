// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.*;
import java.net.URI;
import java.nio.file.*;
import java.util.*;
import javax.tools.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static java.nio.charset.StandardCharsets.UTF_8;
import static javax.tools.JavaFileObject.Kind.*;
import static javax.tools.StandardLocation.*;
import static org.junit.jupiter.api.Assertions.*;

class CompilerFileManagerTest {
    @TempDir Path folder;
    private final JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();

    @Test
    void inMemorySourceRejectsWritesAndReturnsItsCharacters() throws Exception {
        SimpleJavaFileObject source = assertInstanceOf(SimpleJavaFileObject.class,
                SimpleJavaFileObject.forSource(URI.create("mem:///demo/Unit.java"), "class Unit {}"));
        assertEquals("/demo/Unit.java", source.getName());
        assertEquals(SOURCE, source.getKind());
        assertTrue(source.isNameCompatible("Unit", SOURCE));
        assertFalse(source.isNameCompatible("Other", SOURCE));
        assertFalse(source.isNameCompatible("Unit", CLASS));
        assertNull(source.getAccessLevel());
        assertNull(source.getNestingKind());
        assertEquals(0, source.getLastModified());
        assertFalse(source.delete());
        assertEquals("class Unit {}", source.getCharContent(false).toString());
        try (Reader input = source.openReader(true)) { assertEquals('c', input.read()); }
        assertThrows(UnsupportedOperationException.class, source::openOutputStream);
        assertThrows(UnsupportedOperationException.class, source::openInputStream);
        assertThrows(UnsupportedOperationException.class, source::openWriter);
        assertTrue(source.toString().contains("Unit.java"));
    }

    @Test
    void invalidSourceReportsTheOriginalDiagnosticWithAPosition() throws IOException {
        DiagnosticCollector<JavaFileObject> collected = new DiagnosticCollector<>();
        DiagnosticCollector<JavaFileObject> copy = new DiagnosticCollector<>();
        DiagnosticListener<JavaFileObject> listener = collected;
        JavaFileObject source = SimpleJavaFileObject.forSource(URI.create("mem:///Wrong.java"),
                "class Wrong { int missing = ; }");
        try (var manager = compiler.getStandardFileManager(null, Locale.ROOT, UTF_8)) {
            manager.setLocationFromPaths(CLASS_OUTPUT, List.of(folder));
            JavaCompiler.CompilationTask task = compiler.getTask(null, manager, diagnostic -> {
                listener.report(diagnostic);
                copy.report(diagnostic);
            }, List.of("-proc:none"), null, List.of(source));
            task.addModules(List.of("java.base"));
            assertFalse(task.call());
            var issue = collected.getDiagnostics().getFirst();
            assertSame(issue, copy.getDiagnostics().getFirst());
            assertEquals(Diagnostic.Kind.ERROR, issue.getKind());
            assertTrue(issue.getPosition() > 0);
            assertTrue(issue.getCode().startsWith("compiler.err."));
            assertFalse(Files.exists(folder.resolve("Wrong.class")));
        }
    }

    @Test
    void forwardedResourcesKeepTheirPathAndEncoding() throws Exception {
        StandardJavaFileManager standard = compiler.getStandardFileManager(null, Locale.ROOT, UTF_8);
        standard.setLocationFromPaths(CLASS_OUTPUT, List.of(folder));
        standard.setLocationFromPaths(CLASS_PATH, List.of(folder));
        var delegate = new ForwardingJavaFileManager<StandardJavaFileManager>(standard) {};
        try {
            JavaFileManager manager = delegate;
            assertTrue(CLASS_OUTPUT.isOutputLocation());
            assertTrue(SYSTEM_MODULES.isModuleOrientedLocation());
            assertTrue(delegate.hasLocation(CLASS_PATH));
            assertNotNull(delegate.getClassLoader(CLASS_PATH));
            assertEquals(-1, delegate.isSupportedOption("--unknown-demo-option"));
            var resource = manager.getFileForOutput(CLASS_OUTPUT, "demo", "sample.txt", null);
            var wrapper = new ForwardingFileObject<FileObject>(resource) {};
            try (Writer writer = wrapper.openWriter()) { writer.write("東京"); }
            try (InputStream input = wrapper.openInputStream()) {
                assertEquals("東京", new String(input.readAllBytes(), UTF_8));
            }
            try (OutputStream output = wrapper.openOutputStream()) { output.write(65); }
            try (Reader reader = wrapper.openReader(false)) { assertEquals('A', reader.read()); }
            manager.flush();
            var duplicate = manager.getFileForOutputForOriginatingFiles(CLASS_OUTPUT, "demo", "sample.txt", resource);
            assertTrue(manager.isSameFile(resource, duplicate));
            var fromPath = delegate.getFileForInput(CLASS_PATH, "demo", "sample.txt");
            assertTrue(delegate.isSameFile(resource, fromPath));
            assertTrue(delegate.contains(CLASS_PATH, fromPath));
            var target = manager.getJavaFileForOutputForOriginatingFiles(CLASS_OUTPUT, "demo.Sample", CLASS, resource);
            assertEquals(folder.resolve("demo/Sample.class"), standard.asPath(target));
            assertNull(target.getNestingKind());
            assertNull(target.getAccessLevel());
        } finally {
            delegate.close();
        }
    }

    @Test
    void moduleAndClassLookupReturnTheSameFile() throws IOException {
        try (var files = new ForwardingJavaFileManager<>(
                compiler.getStandardFileManager(null, Locale.ROOT, UTF_8)) {}) {
            var module = files.getLocationForModule(SYSTEM_MODULES, "java.base");
            assertEquals("java.base", files.inferModuleName(module));
            var type = files.getJavaFileForInput(module, "java.lang.String", CLASS);
            assertNotNull(type);
            assertEquals("java.lang.String", files.inferBinaryName(module, type));
            assertEquals(module, files.getLocationForModule(SYSTEM_MODULES, type));
            boolean found = false;
            for (var group : files.listLocationsForModules(SYSTEM_MODULES)) found |= group.contains(module);
            assertTrue(found);
            boolean listed = false;
            for (var file : files.list(module, "java.lang", Set.of(CLASS), false)) {
                if (file.isNameCompatible("String", CLASS)) listed = files.isSameFile(file, type);
            }
            assertTrue(listed);
        }
    }

    @Test
    @SuppressWarnings("deprecation")
    void legacyAndModernPathOverloadsAgree() throws IOException {
        Path source = Files.writeString(folder.resolve("Sample.java"), "class Sample {}");
        try (StandardJavaFileManager manager = compiler.getStandardFileManager(null, Locale.ROOT, UTF_8)) {
            Iterable<Path> paths = List.of(source);
            var byPath = manager.getJavaFileObjectsFromPaths(paths).iterator().next();
            var byFile = manager.getJavaFileObjectsFromFiles(List.of(source.toFile())).iterator().next();
            assertTrue(manager.isSameFile(byPath, byFile));
            assertEquals(source, manager.asPath(byPath));
        }
    }

    @Test void commandLineCompilerReportsVersionAndRejectsBadOptions() {
        var javac = java.util.spi.ToolProvider.findFirst("javac").orElseThrow();
        assertEquals("javac", javac.name());
        var output = new StringWriter();
        var errors = new StringWriter();
        var out = new PrintWriter(output, true);
        var err = new PrintWriter(errors, true);
        assertEquals(0, javac.run(out, err, "--version"));
        assertTrue(output.toString().startsWith("javac " + Runtime.version().feature()));
        assertEquals("", errors.toString());
        assertEquals(2, javac.run(out, err, "--nonexistent-option"));
        assertTrue(errors.toString().contains("--nonexistent-option"));
    }

    @Test void failedCompilationLeavesThePreviousClassIntact() throws Exception {
        var javac = java.util.spi.ToolProvider.findFirst("javac").orElseThrow();
        var source = folder.resolve("Value.java");
        var binary = folder.resolve("Value.class");
        var diagnostics = new StringWriter();
        var writer = new PrintWriter(diagnostics, true);
        Files.writeString(source, "public class Value { int value = 12; }");
        assertEquals(0, javac.run(writer, writer, "-proc:none", source.toString()));
        byte[] compiled = Files.readAllBytes(binary);
        assertEquals(0xcafebabe, java.nio.ByteBuffer.wrap(compiled).getInt());
        Files.writeString(source, "public class Value { int value = ; }");
        assertEquals(1, javac.run(writer, writer, "-proc:none", source.toString()));
        assertTrue(diagnostics.toString().contains("Value.java:1"));
        assertArrayEquals(compiled, Files.readAllBytes(binary));
    }

    @Test void forwardingManagerLoadsAServiceFromTheConfiguredClassPath() throws Exception {
        StandardJavaFileManager.PathFactory local = (first, more) -> folder.resolve(Path.of(first, more));
        var source = local.getPath("src", "demo", "Action.java");
        Files.createDirectories(source.getParent());
        Files.writeString(source, """
                package demo;
                public class Action implements Runnable {
                    private boolean ran;
                    public void run() { ran = true; }
                    public String toString() { return ran ? "done" : "waiting"; }
                }
                """);
        var descriptor = local.getPath("META-INF", "services", "java.lang.Runnable");
        Files.createDirectories(descriptor.getParent());
        Files.writeString(descriptor, "demo.Action\n");
        try (var standard = compiler.getStandardFileManager(null, Locale.ROOT, UTF_8)) {
            standard.setLocationFromPaths(CLASS_OUTPUT, List.of(folder));
            standard.setLocationFromPaths(CLASS_PATH, List.of(folder));
            var sources = standard.getJavaFileObjects(source);
            assertTrue(compiler.getTask(null, standard, null, List.of("-proc:none"), null, sources).call());
            var forwarding = new ForwardingJavaFileManager<StandardJavaFileManager>(standard) {};
            var action = forwarding.getServiceLoader(CLASS_PATH, Runnable.class).stream()
                    .filter(p -> p.type().getName().equals("demo.Action")).findFirst().orElseThrow().get();
            assertEquals("waiting", action.toString());
            action.run();
            assertEquals("done", action.toString());
        }
    }

    @Test void documentationTaskResolvesModuleTypesAndRejectsLateConfiguration() throws Exception {
        DocumentationTool docs = ToolProvider.getSystemDocumentationTool();
        var source = SimpleJavaFileObject.forSource(URI.create("mem:///demo/Row.java"),
                "package demo; /** Query row. */ public interface Row { /** Row date. */ java.sql.Date date(); }");
        var messages = new StringWriter();
        try (var files = docs.getStandardFileManager(null, Locale.ROOT, UTF_8)) {
            var options = List.of("-quiet", "--no-platform-links", "--add-modules", "java.sql", "-d", folder.toString());
            var task = docs.getTask(messages, files, null, null, options, List.of(source));
            assertTrue(task.call(), messages::toString);
            var html = Files.readString(folder.resolve("demo/Row.html"));
            assertTrue(html.contains("Query row."));
            assertTrue(html.contains("java.sql.Date"));
            assertThrows(IllegalStateException.class, () -> task.addModules(List.of("java.base")));
        }
    }

    @Test void sourceObjectDerivesACompilableClassNameFromItsPath() throws Exception {
        class Generated extends SimpleJavaFileObject {
            Generated(URI location) { super(location, SOURCE); }
            @Override public CharSequence getCharContent(boolean ignoreErrors) {
                String file = Path.of(uri.getPath()).getFileName().toString();
                return "public class " + file.substring(0, file.length() - kind.extension.length()) + " {}";
            }
        }
        var unit = new Generated(URI.create("mem:///nested/Auto.java"));
        try (var files = compiler.getStandardFileManager(null, Locale.ROOT, UTF_8)) {
            files.setLocationFromPaths(CLASS_OUTPUT, List.of(folder));
            assertTrue(compiler.getTask(null, files, null, List.of("-proc:none"), null, List.of(unit)).call());
            assertTrue(Files.size(folder.resolve("Auto.class")) > 0);
        }
    }
}
