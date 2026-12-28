// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/8156180/T8156180.java
class Compilec85b4a93723bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment/8156180");
        fixture("T8156180.out",
                "T8156180.java:14:18: compiler.err.var.might.not.have.been.initialized: a1\nT8156180.java:15:20: compiler.err.var.might.not.have.been.initialized: b1\nT8156180.java:16:22: compiler.err.var.might.not.have.been.initialized: c1\nT8156180.java:17:24: compiler.err.var.might.not.have.been.initialized: d1\n4 errors\n");
        fixture("T8156180.java",
                "\n\n\n\n\n\n\n\nclass T8156180 {\n    public final int a1, b1, c1, d1;\n    public int a2, b2, c2, d2;\n\n    T8156180(int value) {\n        a2 = this.a1;\n        b2 = (this).b1;\n        c2 = ((this)).c1;\n        d2 = (((this))).d1;\n        a1 = value;\n        b1 = value;\n        c1 = value;\n        d1 = value;\n    }\n}\n");
        checkCompile(true, "T8156180.out", "-XDrawDiagnostics", "T8156180.java");
    }
}
