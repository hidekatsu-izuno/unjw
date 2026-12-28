// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/Private.java
class Compile2613fdad99bfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("Private.out",
                "Private.java:14:5: compiler.err.method.does.not.override.superclass\n1 error\n");
        fixture("Private.java",
                "\n\n\n\n\n\n\n\npublic class Private {\n    private void m() {}\n}\n\nclass Bar extends Private {\n    @Override\n    private void m() {}\n}\n");
        checkCompile(true, "Private.out", "-XDrawDiagnostics", "Private.java");
    }
}
