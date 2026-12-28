// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T5048776.java
class Compilef144f5055a7bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T5048776a.out",
                "");
        fixture("T5048776.java",
                "\n\n\n\n\n\nclass A1 {\n    void foo(Object[] args) { }\n}\n\nclass A1a extends A1 {\n    void foo(Object... args) { }\n}\n\nclass A2 {\n    void foo(Object... args) { }\n}\n\nclass A2a extends A2 {\n    void foo(Object[] args) { }\n}\n");
        fixture("T5048776b.out",
                "T5048776.java:12:10: compiler.warn.override.varargs.missing: (compiler.misc.varargs.override: foo(java.lang.Object...), A1a, foo(java.lang.Object[]), A1)\nT5048776.java:20:10: compiler.warn.override.varargs.extra: (compiler.misc.varargs.override: foo(java.lang.Object[]), A2a, foo(java.lang.Object...), A2)\n2 warnings\n");
        checkCompile(false, "T5048776a.out", "-XDrawDiagnostics", "T5048776.java");
        checkCompile(false, "T5048776b.out", "-XDrawDiagnostics", "-Xlint:all", "T5048776.java");
    }
}
