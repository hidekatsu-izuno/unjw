// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrLint.java
class Compilea2ca1fcc403cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrLint.out",
                "TwrLint.java:14:15: compiler.warn.try.explicit.close.call\nTwrLint.java:13:21: compiler.warn.try.resource.not.referenced: r3\n2 warnings\n");
        fixture("TwrLint.java",
                "\n\n\n\n\n\n\n\nclass TwrLint implements AutoCloseable {\n    private static void test1() {\n        try(TwrLint r1 = new TwrLint();\n            TwrLint r2 = new TwrLint();\n            TwrLint r3 = new TwrLint()) {\n            r1.close();   // The resource's close\n            r2.close(42); // *Not* the resource's close\n            // r3 not referenced\n        }\n\n    }\n\n    @SuppressWarnings(\"try\")\n    private static void test2() {\n        try(@SuppressWarnings(\"deprecation\") AutoCloseable r4 =\n            new DeprecatedAutoCloseable()) {\n            // r4 not referenced - but no warning is generated because of @SuppressWarnings\n        } catch(Exception e) {\n            ;\n        }\n    }\n\n    /**\n     * The AutoCloseable method of a resource.\n     */\n    @Override\n    public void close () {\n        return;\n    }\n\n    /**\n     * <em>Not</em> the AutoCloseable method of a resource.\n     */\n    public void close (int arg) {\n        return;\n    }\n}\n\n@Deprecated\nclass DeprecatedAutoCloseable implements AutoCloseable {\n    public DeprecatedAutoCloseable(){super();}\n\n    @Override\n    public void close () {\n        return;\n    }\n}\n");
        checkCompile(false, "TwrLint.out", "-Xlint:try,deprecation", "-XDrawDiagnostics", "TwrLint.java");
    }
}
