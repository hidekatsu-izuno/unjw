// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4721062b.java
class Compilecf5da7f21179Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4721062b.out",
                "T4721062b.java:14:13: compiler.err.var.might.not.have.been.initialized: i\n1 error\n");
        fixture("T4721062b.java",
                "\n\n\n\n\n\n\n\n\nclass T4721062b {\n    final int i;\n    T4721062b(boolean b) {\n        if (b)\n            return;\n        i = 1;\n    }\n}\n");
        checkCompile(true, "T4721062b.out", "-XDrawDiagnostics", "T4721062b.java");
    }
}
