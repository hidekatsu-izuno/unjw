// SPDX-License-Identifier: Apache-2.0
package others;

import com.sun.source.util.JavacTask;
import java.nio.file.*;
import java.util.List;
import javax.tools.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class CompilerHeaderStateTest {
    @Test void analyzeAndGenerateShareTheSameSourceSnapshot(@TempDir Path dir) throws Exception {
        var source = Files.writeString(dir.resolve("Snapshot.java"),
                "class Snapshot { @java.lang.annotation.Native static final int VALUE = 31; }");
        var compiler = ToolProvider.getSystemJavaCompiler();
        try (var files = compiler.getStandardFileManager(null, null, null)) {
            files.setLocationFromPaths(StandardLocation.CLASS_OUTPUT, List.of(dir));
            files.setLocationFromPaths(StandardLocation.NATIVE_HEADER_OUTPUT, List.of(dir));
            var task = (JavacTask) compiler.getTask(null, files, null, List.of("-proc:none"), null,
                    files.getJavaFileObjects(source));
            var root = task.analyze().iterator().next();
            assertSame(root, task.getElements().getTypeElement("Snapshot"));
            assertFalse(Files.exists(dir.resolve("Snapshot.h")));
            Files.writeString(source, "class Snapshot { static final int VALUE = 42; }");
            var outputs = task.generate().iterator();
            assertEquals(JavaFileObject.Kind.CLASS, outputs.next().getKind());
            assertFalse(outputs.hasNext());
            assertTrue(Files.readString(dir.resolve("Snapshot.h")).contains("#define Snapshot_VALUE 31L"));
        }
    }

    @Test void callDistinguishesLocalAnnotationAndNonConstantFields(@TempDir Path dir) throws Exception {
        var source = Files.writeString(dir.resolve("Mixed.java"), """
                @interface Native {}
                class Unrelated { @Native static final int N = 2; }
                class Mixed {
                    @java.lang.annotation.Native static final int CODE = 6 * 7;
                    static final int RUNTIME = Integer.parseInt("1");
                    static int mutable = 9;
                    final int instance = 3;
                }
                """);
        var compiler = ToolProvider.getSystemJavaCompiler();
        try (var files = compiler.getStandardFileManager(null, null, null)) {
            var options = List.of("-d", dir.toString(), "-h", dir.toString(), "-proc:none");
            var task = compiler.getTask(null, files, null, options, null, files.getJavaFileObjects(source));
            assertTrue(task.call());
            assertThrows(IllegalStateException.class, task::call);
        }
        assertTrue(Files.exists(dir.resolve("Unrelated.class")));
        assertFalse(Files.exists(dir.resolve("Unrelated.h")));
        var header = Files.readString(dir.resolve("Mixed.h"));
        assertTrue(header.contains("#define Mixed_CODE 42L"));
        assertFalse(header.contains("Mixed_RUNTIME"));
        assertFalse(header.contains("Mixed_mutable"));
        assertFalse(header.contains("Mixed_instance"));
    }

    @Test void compileErrorDoesNotPublishPartialHeader(@TempDir Path dir) throws Exception {
        var source = Files.writeString(dir.resolve("Broken.java"),
                "class Broken { @java.lang.annotation.Native static final int N = missing; }");
        var compiler = ToolProvider.getSystemJavaCompiler();
        var errors = new DiagnosticCollector<JavaFileObject>();
        try (var files = compiler.getStandardFileManager(errors, null, null)) {
            var options = List.of("-d", dir.toString(), "-h", dir.toString(), "-proc:none");
            assertFalse(compiler.getTask(null, files, errors, options, null, files.getJavaFileObjects(source)).call());
        }
        assertTrue(errors.getDiagnostics().stream().anyMatch(d -> d.getKind() == Diagnostic.Kind.ERROR));
        assertFalse(Files.exists(dir.resolve("Broken.h")));
        assertFalse(Files.exists(dir.resolve("Broken.class")));
    }
}
