// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/GenLit2.java
class Compilef0d4294ec56dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("GenLit2.out",
                "GenLit2.java:13:18: compiler.err.type.var.cant.be.deref\n1 error\n");
        fixture("GenLit2.java",
                "\n\n\n\n\n\n\n\n\npackage genLit2;\n\nclass U<T> {\n    Class t = T[].class;\n}\n");
        checkCompile(true, "GenLit2.out", "-XDrawDiagnostics", "GenLit2.java");
    }
}
