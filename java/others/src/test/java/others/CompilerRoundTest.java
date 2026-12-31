// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.URI;
import java.nio.file.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.*;
import javax.lang.model.element.*;
import javax.tools.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class CompilerRoundTest {
    @TempDir Path output;

    @SupportedOptions("suffix")
    @SupportedAnnotationTypes("java.lang.Deprecated")
    @SupportedSourceVersion(SourceVersion.RELEASE_25)
    private static class Generator extends AbstractProcessor {
        Generator() { super(); }
        final List<String> results = new ArrayList<>();

        @Override public Iterable<? extends Completion> getCompletions(Element element, AnnotationMirror annotation,
                ExecutableElement member, String prefix) {
            if (member.getSimpleName().contentEquals("since") && "25".startsWith(prefix))
                return List.of(Completions.of("25"));
            return List.of();
        }

        @Override public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment round) {
            if (round.processingOver()) {
                results.add(round.errorRaised() ? "failed" : "finished");
                return true;
            }
            for (Element element : round.getElementsAnnotatedWith(Deprecated.class)) {
                AnnotatedConstruct source = element;
                var annotation = source.getAnnotation(Deprecated.class);
                String name = element.getSimpleName() + processingEnv.getOptions().get("suffix");
                processingEnv.getMessager().printWarning("generating " + name);
                try (var writer = processingEnv.getFiler().createSourceFile(name, element).openWriter()) {
                    writer.write("@javax.annotation.processing.Generated(value=\"fixture\","
                            + "date=\"2026-01-01\",comments=\"since " + annotation.since() + "\") class " + name + " {}");
                } catch (IOException e) {
                    throw new UncheckedIOException(e);
                }
                results.add("input " + element.getSimpleName());
            }
            for (AnnotatedConstruct item : round.getRootElements()) {
                for (var generated : item.getAnnotationsByType(Generated.class)) {
                    results.add(String.join("+", generated.value()) + " " + generated.date() + " " + generated.comments());
                }
            }
            return true;
        }
    }

    private static class Forwarder implements Processor {
        final Processor target;
        int rounds;
        Forwarder(Processor target) { this.target = target; }
        public Set<String> getSupportedOptions() { return target.getSupportedOptions(); }
        public Set<String> getSupportedAnnotationTypes() { return target.getSupportedAnnotationTypes(); }
        public SourceVersion getSupportedSourceVersion() { return target.getSupportedSourceVersion(); }
        public void init(ProcessingEnvironment environment) { target.init(environment); }
        public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment round) {
            rounds++;
            if (!round.processingOver() && target instanceof AbstractProcessor processor)
                return processor.process(annotations, round);
            return target.process(annotations, round);
        }
        public Iterable<? extends Completion> getCompletions(Element element, AnnotationMirror annotation,
                ExecutableElement member, String text) {
            return target.getCompletions(element, annotation, member, text);
        }
    }

    @Test void generatedSourceBecomesInputBeforeTheFinalRound() throws Exception {
        var compiler = ToolProvider.getSystemJavaCompiler();
        var diagnostics = new DiagnosticCollector<JavaFileObject>();
        var source = SimpleJavaFileObject.forSource(URI.create("string:///Input.java"),
                "@Deprecated(since=\"22\") class Input {} class Other {}");
        var generator = new Generator();
        var processor = new Forwarder(generator);
        var options = InvocationEvidence.observed(SupportedOptions.class,
                Generator.class.getAnnotation(SupportedOptions.class));
        var types = InvocationEvidence.observed(SupportedAnnotationTypes.class,
                Generator.class.getAnnotation(SupportedAnnotationTypes.class));
        var version = InvocationEvidence.observed(SupportedSourceVersion.class,
                Generator.class.getAnnotation(SupportedSourceVersion.class));
        assertEquals(Set.of(options.value()), processor.getSupportedOptions());
        assertEquals(Set.of(types.value()), processor.getSupportedAnnotationTypes());
        assertEquals(version.value(), processor.getSupportedSourceVersion());
        try (var files = compiler.getStandardFileManager(diagnostics, Locale.ROOT, null)) {
            files.setLocationFromPaths(StandardLocation.SOURCE_OUTPUT, List.of(output));
            files.setLocationFromPaths(StandardLocation.CLASS_OUTPUT, List.of(output));
            var task = compiler.getTask(null, files, diagnostics,
                    List.of("-Asuffix=Copy", "-proc:only"), null, List.of(source));
            task.setProcessors(List.of(processor));
            assertTrue(task.call(), () -> diagnostics.getDiagnostics().toString());
        }
        assertEquals(3, processor.rounds);
        assertEquals(List.of("input Input", "fixture 2026-01-01 since 22", "finished"), generator.results);
        assertTrue(Files.readString(output.resolve("InputCopy.java")).contains("class InputCopy"));
        assertFalse(Files.exists(output.resolve("OtherCopy.java")));
        assertEquals(List.of("generating InputCopy"), diagnostics.getDiagnostics().stream()
                .filter(d -> d.getKind() == Diagnostic.Kind.WARNING).map(d -> d.getMessage(Locale.ROOT)).toList());
    }

    @Test void processorOffersCompletionsOnlyForMatchingMemberAndPrefix() throws Exception {
        var compiler = ToolProvider.getSystemJavaCompiler();
        var source = SimpleJavaFileObject.forSource(URI.create("string:///Item.java"),
                "@Deprecated(since=\"2\") class Item {}");
        try (var files = compiler.getStandardFileManager(null, Locale.ROOT, null)) {
            var task = (com.sun.source.util.JavacTask) compiler.getTask(null, files, null,
                    List.of("-proc:none"), null, List.of(source));
            var item = task.analyze().iterator().next();
            var annotation = item.getAnnotationMirrors().getFirst();
            var member = annotation.getElementValues().keySet().iterator().next();
            Processor processor = new Forwarder(new Generator());
            var proposal = processor.getCompletions(item, annotation, member, "2").iterator().next();
            assertEquals("25", proposal.getValue());
            assertEquals("", proposal.getMessage());
            assertFalse(processor.getCompletions(item, annotation, member, "1").iterator().hasNext());
        }
    }

    @Test void jakartaSourceMarkersDriveAFieldManifestBeforeClassEmission() throws Exception {
        var source = SimpleJavaFileObject.forSource(URI.create("string:///Invoice.java"), """
                import jakarta.annotation.*;
                @Generated(value={"schema","invoice"}, date="2026-03-01", comments="v2")
                class Invoice {
                    @Nonnull String code;
                    @Nullable String note;
                    String unmarked;
                }
                """);
        var compiler = ToolProvider.getSystemJavaCompiler();
        var diagnostics = new DiagnosticCollector<JavaFileObject>();
        try (var files = compiler.getStandardFileManager(diagnostics, Locale.ROOT, null)) {
            var jar = jakarta.annotation.Generated.class.getProtectionDomain().getCodeSource().getLocation();
            files.setLocationFromPaths(StandardLocation.CLASS_PATH, List.of(Path.of(jar.toURI())));
            files.setLocationFromPaths(StandardLocation.CLASS_OUTPUT, List.of(output));
            var task = (com.sun.source.util.JavacTask) compiler.getTask(null, files, diagnostics,
                    List.of("-proc:none"), null, List.of(source));
            var invoice = task.analyze().iterator().next();
            var origin = InvocationEvidence.observed(jakarta.annotation.Generated.class,
                    invoice.getAnnotation(jakarta.annotation.Generated.class));
            var manifest = new ArrayList<String>();
            manifest.add(String.join("/", origin.value()) + " " + origin.date() + " " + origin.comments());
            for (var field : javax.lang.model.util.ElementFilter.fieldsIn(invoice.getEnclosedElements())) {
                var required = field.getAnnotation(jakarta.annotation.Nonnull.class);
                var optional = field.getAnnotation(jakarta.annotation.Nullable.class);
                if (required != null) {
                    InvocationEvidence.observed(jakarta.annotation.Nonnull.class, required);
                    manifest.add("required " + field.getSimpleName());
                } else if (optional != null) {
                    InvocationEvidence.observed(jakarta.annotation.Nullable.class, optional);
                    manifest.add("optional " + field.getSimpleName());
                }
            }
            assertEquals(List.of("schema/invoice 2026-03-01 v2", "required code", "optional note"), manifest);
            task.generate();
        }
        assertTrue(diagnostics.getDiagnostics().isEmpty(), diagnostics.getDiagnostics().toString());
        try (var loader = new java.net.URLClassLoader(new java.net.URL[]{output.toUri().toURL()}, getClass().getClassLoader())) {
            var loaded = loader.loadClass("Invoice");
            assertNull(loaded.getAnnotation(jakarta.annotation.Generated.class));
            assertNotNull(loaded.getDeclaredField("code").getAnnotation(jakarta.annotation.Nonnull.class));
            assertNotNull(loaded.getDeclaredField("note").getAnnotation(jakarta.annotation.Nullable.class));
        }
    }
}
