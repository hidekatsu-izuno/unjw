// SPDX-License-Identifier: Apache-2.0
package others;

import com.sun.source.util.JavacTask;
import java.net.URI;
import java.util.*;
import javax.lang.model.element.*;
import javax.lang.model.element.ModuleElement.*;
import javax.lang.model.type.NoType;
import javax.lang.model.util.*;
import javax.tools.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class ModuleDirectiveTest {
    private static class Summary implements DirectiveVisitor<String, String> {
        public String visitRequires(RequiresDirective item, String prefix) {
            return prefix + item.getDependency().getQualifiedName();
        }
        public String visitExports(ExportsDirective item, String prefix) {
            return prefix + item.getPackage().getQualifiedName();
        }
        public String visitOpens(OpensDirective item, String prefix) {
            var targets = item.getTargetModules();
            return prefix + item.getPackage().getQualifiedName() + " -> " + (targets == null ? "*"
                    : String.join(",", targets.stream().map(m -> m.getQualifiedName().toString()).toList()));
        }
        public String visitProvides(ProvidesDirective item, String prefix) {
            return prefix + item.getService().getQualifiedName() + " -> "
                    + item.getImplementations().getFirst().getQualifiedName();
        }
        public String visitUses(UsesDirective item, String prefix) {
            return prefix + item.getService().getQualifiedName();
        }
    }

    private static JavaFileObject source(String name, String text) {
        return SimpleJavaFileObject.forSource(URI.create("string:///" + name + ".java"), text);
    }

    @Test void dispatchPreservesQualifiedAndUnqualifiedOpensAndServiceMapping() throws Exception {
        var compiler = ToolProvider.getSystemJavaCompiler();
        var units = List.of(source("module-info", """
                module fixture {
                    exports api;
                    opens api to java.base;
                    opens impl;
                    uses api.Work;
                    provides api.Work with impl.Run;
                }
                """), source("api/Work", "package api; public interface Work {}"),
                source("impl/Run", "package impl; public class Run implements api.Work {}"));
        var diagnostics = new DiagnosticCollector<JavaFileObject>();
        try (var files = compiler.getStandardFileManager(diagnostics, Locale.ROOT, null)) {
            var task = (JavacTask) compiler.getTask(null, files, diagnostics, List.of("-proc:none"), null, units);
            task.analyze();
            assertTrue(diagnostics.getDiagnostics().stream().noneMatch(d -> d.getKind() == Diagnostic.Kind.ERROR),
                    () -> diagnostics.getDiagnostics().toString());
            ModuleElement module = task.getElements().getModuleElement("fixture");
            DirectiveVisitor<String, String> summary = new Summary();
            List<? extends Directive> items = module.getDirectives();
            assertEquals(List.of("REQUIRES java.base", "EXPORTS api", "OPENS api -> java.base",
                    "OPENS impl -> *", "USES api.Work", "PROVIDES api.Work -> impl.Run"),
                    items.stream().map(d -> d.accept(summary, d.getKind() + " ")).toList());
            assertEquals("+api", summary.visitExports(ElementFilter.exportsIn(items).getFirst(), "+"));
            assertEquals("+impl -> *", summary.visitOpens(ElementFilter.opensIn(items).getLast(), "+"));
            assertEquals("+api.Work -> impl.Run", summary.visitProvides(ElementFilter.providesIn(items).getFirst(), "+"));
            ElementKindVisitor9<String, Void> elements = new ElementKindVisitor9<>("module") {};
            assertEquals("module", elements.visitModule(module, null));
            TypeKindVisitor9<String, Void> types = new TypeKindVisitor9<>("type") {};
            assertEquals("type", types.visitNoTypeAsModule((NoType) module.asType(), null));
            Set<String> packages = new TreeSet<>();
            ElementScanner9<Void, Void> scanner = new ElementScanner9<>() {
                public Void visitPackage(PackageElement p, Void ignored) {
                    packages.add(p.getQualifiedName().toString());
                    return null;
                }
            };
            scanner.visitModule(module, null);
            assertEquals(Set.of("api", "impl"), packages);
        }
    }
}
