// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrLintUnderscore.java
class Compile7de2ea232ea7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrLintUnderscore.java",
                "\n\n\n\n\n\nclass TwrLintUnderscore implements AutoCloseable {\n    private static void test1() {\n        try(TwrLintUnderscore _ = new TwrLintUnderscore()) {\n            // _ cannot be referenced so no lint warning for an unused resource should be emitted\n        }\n    }\n\n    /**\n     * The AutoCloseable method of a resource.\n     */\n    @Override\n    public void close () {\n        return;\n    }\n}\n");
        checkCompile(false, null, "-Xlint:try", "-XDrawDiagnostics", "TwrLintUnderscore.java");
    }
}
