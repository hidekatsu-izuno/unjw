// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/MissingClosingBrace.java
class Compile1936d9845a7fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser");
        fixture("MissingClosingBrace.out",
                "MissingClosingBrace.java:12:5: compiler.err.illegal.start.of.expr\n1 error\n");
        fixture("MissingClosingBrace.java",
                "\n\n\n\n\n\n\npublic class MissingClosingBrace {\n    private void test(int i) {\n        if (i > 0) {\n\n    private int i;\n}\n");
        checkCompile(true, "MissingClosingBrace.out", "-XDrawDiagnostics", "MissingClosingBrace.java");
    }
}
