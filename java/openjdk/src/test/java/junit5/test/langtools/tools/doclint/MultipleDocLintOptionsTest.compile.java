// OpenJDK 25 compiler fixture: test/langtools/tools/doclint/MultipleDocLintOptionsTest.java
class Compile869ac3329f71Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/doclint");
        fixture("MultipleDocLintOptionsTest.out",
                "MultipleDocLintOptionsTest.java:8:5: compiler.err.proc.messager: element not allowed in documentation comments: <html>\nMultipleDocLintOptionsTest.java:8:5: compiler.err.proc.messager: element not closed: html\nMultipleDocLintOptionsTest.java:12:8: compiler.warn.proc.messager: no description for @return\n2 errors\n1 warning\n");
        fixture("MultipleDocLintOptionsTest.java",
                "\n\n\n\n\n\n\n/** <html> */\npublic class MultipleDocLintOptionsTest {\n    /**\n     * .\n     * @return\n     */\n    int emptyReturn() { return -1; }\n\n    /** . */\n    MultipleDocLintOptionsTest() { }\n}\n");
        checkCompile(true, "MultipleDocLintOptionsTest.out", "-Xdoclint:html", "-Xdoclint:missing", "-XDrawDiagnostics", "MultipleDocLintOptionsTest.java");
    }
}
