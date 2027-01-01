// SPDX-License-Identifier: Apache-2.0
import com.sun.source.util.JavacTask;
import java.lang.annotation.Native;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Locale;
import javax.lang.model.util.ElementFilter;
import javax.tools.StandardLocation;
import javax.tools.ToolProvider;

public class JavaCompilerHeaderProbe {
    public static void main(String[] args) throws Exception {
        var compiler = ToolProvider.getSystemJavaCompiler();
        var source = Files.writeString(Path.of("Constants.java"), """
                package fixtures.jni;
                import java.lang.annotation.Native;
                public class Constants {
                    @Native public static final int NEG = -7;
                    static final int EXTRA = 17;
                    static final long LARGE = -12345678987654321L;
                    static final boolean YES = true;
                    static final char LETTER = 'x';
                    static final float SCALE = 1.25f;
                    static final double RATIO = 0.125;
                    static final String TEXT = "abc";
                    static class Inner { @Native static final int INNER = 4; }
                }
                """);
        var headers = Files.createDirectory(Path.of("headers"));
        try (var files = compiler.getStandardFileManager(null, Locale.ROOT, null)) {
            files.setLocationFromPaths(StandardLocation.CLASS_OUTPUT, List.of(Path.of("classes")));
            files.setLocationFromPaths(StandardLocation.NATIVE_HEADER_OUTPUT, List.of(headers));
            var task = (JavacTask) compiler.getTask(null, files, null, List.of("-proc:none"),
                    null, files.getJavaFileObjects(source));
            var root = task.analyze().iterator().next();
            var type = task.getElements().getTypeElement("fixtures.jni.Constants");
            System.out.println(root == type);
            System.out.println(task.getTypes().isSameType(root.asType(), type.asType()));
            var field = ElementFilter.fieldsIn(type.getEnclosedElements()).getFirst();
            System.out.println(field.getAnnotation(Native.class) != null);
            System.out.println(Files.exists(headers.resolve("fixtures_jni_Constants.h")));
            int count = 0;
            for (var file : task.generate()) count++;
            System.out.println(count);
        }
        var methods = Files.writeString(Path.of("Methods.java"), """
                package fixtures.jni;
                public class Methods {
                    public native int test(int[] n, String text);
                    public static native void echo_(long value);
                    public static native void echo_(String value);
                }
                class Plain { static final int NO_HEADER = 13; }
                """);
        int result = compiler.run(null, null, null, "-proc:none", "-d", "classes",
                "-h", headers.toString(), methods.toString());
        if (result != 0) throw new AssertionError(result);
        System.out.println(Files.exists(headers.resolve("fixtures_jni_Plain.h")));
        for (String name : List.of("Constants", "Constants_Inner", "Methods")) {
            System.out.println(Files.readString(headers.resolve("fixtures_jni_" + name + ".h")));
        }
    }
}
