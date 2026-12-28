// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/Warn1.java
class Compile79367f1dbb70Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs");
        fixture("Warn1.java",
                "\n\n\n\n\n\n\n\n\n\n\npackage varargs.warn1;\n\nclass T {\n    static void f(String fmt, Object... args) {}\n\n    public static void main(String[] args) {\n        f(\"foo\", args);\n    }\n}\n");
        fixture("Warn1.out",
                "Warn1.java:18:18: compiler.warn.inexact.non-varargs.call: java.lang.Object, java.lang.Object[]\n1 warning\n");
        checkCompile(false, null, "Warn1.java");
        checkCompile(false, "Warn1.out", "-XDrawDiagnostics", "Warn1.java");
        checkCompile(false, null, "-Werror", "-nowarn", "Warn1.java");
    }
}
