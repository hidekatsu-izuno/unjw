// SPDX-License-Identifier: Apache-2.0
package others;

import com.sun.source.util.JavacTask;
import java.io.*;
import java.lang.annotation.*;
import java.net.URLClassLoader;
import java.nio.file.*;
import java.util.*;
import javax.lang.model.util.ElementFilter;
import javax.tools.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

class CompilerAnnotationBehaviorTest {
    @Test void sourceAnnotationsGuideHeaderEmissionAndOverrideDispatch(@TempDir Path dir) throws Exception {
        var source = Files.writeString(dir.resolve("Example.java"), """
                import java.lang.annotation.Native;
                import java.util.function.IntUnaryOperator;
                public class Example implements IntUnaryOperator {
                    @Native public static final int STEP = 7;
                    @Override public int applyAsInt(int operand) { return operand + STEP; }
                }
                """);
        var compiler = ToolProvider.getSystemJavaCompiler();
        try (var files = compiler.getStandardFileManager(null, Locale.ROOT, null)) {
            files.setLocationFromPaths(StandardLocation.CLASS_OUTPUT, List.of(dir));
            files.setLocationFromPaths(StandardLocation.NATIVE_HEADER_OUTPUT, List.of(dir));
            var task = (JavacTask) compiler.getTask(null, files, null, List.of("-proc:none"), null,
                    files.getJavaFileObjects(source));
            task.analyze();
            var type = task.getElements().getTypeElement("Example");
            var fields = ElementFilter.fieldsIn(type.getEnclosedElements());
            observed(Native.class, fields.getFirst().getAnnotation(Native.class));
            var method = ElementFilter.methodsIn(type.getEnclosedElements()).getFirst();
            observed(Override.class, method.getAnnotation(Override.class));
            var operator = task.getElements().getTypeElement("java.util.function.IntUnaryOperator");
            assertTrue(task.getElements().isFunctionalInterface(operator));
            var contract = ElementFilter.methodsIn(operator.getEnclosedElements()).stream()
                    .filter(m -> m.getSimpleName().contentEquals("applyAsInt")).findFirst().orElseThrow();
            assertTrue(task.getElements().overrides(method, contract, type));
            task.generate();
        }
        assertTrue(Files.readString(dir.resolve("Example.h")).contains("#define Example_STEP 7L"));
        try (var loader = new URLClassLoader(new java.net.URL[]{dir.toUri().toURL()})) {
            var type = loader.loadClass("Example");
            var operator = (java.util.function.IntUnaryOperator) type.getConstructor().newInstance();
            observed(FunctionalInterface.class, java.util.function.IntUnaryOperator.class.getAnnotation(FunctionalInterface.class));
            assertEquals(12, operator.applyAsInt(5));
            assertNull(type.getMethod("applyAsInt", int.class).getAnnotation(Override.class));
        }
    }

    @SafeVarargs
    static <T> List<T> concatenate(List<T>... lists) {
        List<T> result = new ArrayList<>();
        for (var list : lists) result.addAll(list);
        return result;
    }

    @Test void genericVarargsPreserveTheCallerArrayAndReturnIndependentStorage() throws Exception {
        var method = CompilerAnnotationBehaviorTest.class.getDeclaredMethod("concatenate", List[].class);
        observed(SafeVarargs.class, method.getAnnotation(SafeVarargs.class));
        assertTrue(method.isVarArgs());
        var first = new ArrayList<>(List.of("a", "b"));
        var merged = concatenate(first, List.of("c"));
        first.clear();
        assertEquals(List.of("a", "b", "c"), merged);
    }

    @Test void formatterReportsBothTheConversionAndTheOffendingType() {
        var error = assertThrows(IllegalFormatException.class, () -> String.format(Locale.ROOT, "%d", "12"));
        observed(IllegalFormatException.class, error);
        var conversion = assertInstanceOf(IllegalFormatConversionException.class, error);
        assertEquals('d', conversion.getConversion());
        assertEquals(String.class, conversion.getArgumentClass());
    }

    @Inherited @Documented @Retention(RetentionPolicy.RUNTIME)
    @interface Group { String value(); }
    @Group("common") static class Parent {}
    static class Child extends Parent {}
    @Group("specific") static class Local extends Child {}

    @Test void inheritedMetadataCanBeOverriddenWithoutChangingTheParent() {
        var annotation = Child.class.getAnnotation(Group.class);
        observed(Inherited.class, annotation.annotationType().getAnnotation(Inherited.class));
        observed(Documented.class, annotation.annotationType().getAnnotation(Documented.class));
        assertNull(Child.class.getDeclaredAnnotation(Group.class));
        assertEquals("common", annotation.value());
        assertEquals("specific", Local.class.getAnnotation(Group.class).value());
        assertEquals(annotation, Parent.class.getDeclaredAnnotation(Group.class));
    }
}
