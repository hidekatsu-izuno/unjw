// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6230128.java
class Compilec87c5bd345e6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6230128.out",
                "T6230128.java:11:10: compiler.err.override.weaker.access: (compiler.misc.cant.override: foo(java.lang.Object...), A1a, foo(java.lang.Object[]), A1), public\n1 error\n");
        fixture("T6230128.java",
                "\n\n\n\n\nclass A1 {\n    public void foo(Object[] args) { }\n}\n\nclass A1a extends A1 {\n    void foo(Object... args) { }\n}\n");
        checkCompile(true, "T6230128.out", "-XDrawDiagnostics", "T6230128.java");
    }
}
