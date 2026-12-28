// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/GenLit1.java
class Compile095d4920198cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("GenLit1.out",
                "GenLit1.java:16:5: compiler.err.type.var.cant.be.deref\n1 error\n");
        fixture("GenLit1.java",
                "\n\n\n\n\n\n\n\n\npackage genLit1;\n\n@interface X {\n    Class value();\n}\n\n@X(Z.class)\nclass Y<Z> {\n}\n");
        checkCompile(true, "GenLit1.out", "-XDrawDiagnostics", "GenLit1.java");
    }
}
