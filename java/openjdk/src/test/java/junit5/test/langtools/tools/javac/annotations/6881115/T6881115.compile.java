// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/6881115/T6881115.java
class Compile4fce939b888cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/6881115");
        fixture("T6881115.out",
                "T6881115.java:14:30: compiler.err.duplicate.annotation.member.value: b2, B\nT6881115.java:14:19: compiler.err.annotation.missing.default.value: B, b1\nT6881115.java:15:26: compiler.err.annotation.missing.default.value.1: B, b1,b2\nT6881115.java:15:41: compiler.err.duplicate.annotation.member.value: b2, B\nT6881115.java:15:30: compiler.err.annotation.missing.default.value: B, b1\nT6881115.java:23:19: compiler.err.duplicate.annotation.member.value: b2, B\nT6881115.java:23:8: compiler.err.annotation.missing.default.value: B, b1\nT6881115.java:24:13: compiler.err.annotation.missing.default.value.1: B, b1,b2\nT6881115.java:24:28: compiler.err.duplicate.annotation.member.value: b2, B\nT6881115.java:24:17: compiler.err.annotation.missing.default.value: B, b1\nT6881115.java:25:34: compiler.err.duplicate.annotation.member.value: b2, B\nT6881115.java:25:23: compiler.err.annotation.missing.default.value: B, b1\nT6881115.java:26:28: compiler.err.annotation.missing.default.value.1: B, b1,b2\nT6881115.java:26:43: compiler.err.duplicate.annotation.member.value: b2, B\nT6881115.java:26:32: compiler.err.annotation.missing.default.value: B, b1\n15 errors\n");
        fixture("T6881115.java",
                "import java.lang.annotation.Target;\nimport java.lang.annotation.ElementType;\n\n\n\n\n\n\n\n\n\n@Target({ElementType.TYPE, ElementType.TYPE_PARAMETER, ElementType.ANNOTATION_TYPE})\n@interface A {\n    B b() default @B(b2 = 1, b2 = 2);\n    B[] b_arr() default {@B, @B(b2 = 1, b2 = 2)};\n}\n\n@interface B {\n    String b1();\n    int b2();\n}\n\n@A(b = @B(b2 = 1, b2 = 2),\n   b_arr = {@B, @B(b2 = 1, b2 = 2)})\nclass T6881115<@A(b = @B(b2 = 1, b2 = 2),\n                  b_arr = {@B, @B(b2 = 1, b2 = 2)}) X> {}\n");
        checkCompile(true, "T6881115.out", "-XDrawDiagnostics", "T6881115.java");
    }
}
