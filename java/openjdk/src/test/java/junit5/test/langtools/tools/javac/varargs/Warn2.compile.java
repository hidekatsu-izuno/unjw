// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/Warn2.java
class Compilea409fef504abTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs");
        fixture("Warn2.java",
                "\n\n\n\n\n\n\n\n\n\n\npackage varargs.warn2;\n\nclass T {\n    static void f(String fmt, Object... args) {}\n\n    public static void meth() {\n        f(\"foo\", null);\n    }\n}\n");
        fixture("Warn2.out",
                "Warn2.java:18:18: compiler.warn.inexact.non-varargs.call: java.lang.Object, java.lang.Object[]\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "Warn2.java");
        checkCompile(true, "Warn2.out", "-XDrawDiagnostics", "-Werror", "Warn2.java");
        checkCompile(false, null, "-Werror", "-nowarn", "Warn2.java");
    }
}
