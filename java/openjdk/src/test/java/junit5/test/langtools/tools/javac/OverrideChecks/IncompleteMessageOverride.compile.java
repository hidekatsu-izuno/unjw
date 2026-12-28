// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/IncompleteMessageOverride.java
class Compile582d2a23a915Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("IncompleteMessageOverride.out",
                "IncompleteMessageOverride.java:15:25: compiler.err.override.weaker.access: (compiler.misc.cant.override: m(), Sub, m(), Super), package\n1 error\n");
        fixture("IncompleteMessageOverride.java",
                "\n\n\n\n\n\n\n\n\nclass Super {\n    static void m() {}\n}\n\nclass Sub extends Super {\n    private static void m() {}\n}\n");
        checkCompile(true, "IncompleteMessageOverride.out", "-XDrawDiagnostics", "IncompleteMessageOverride.java");
    }
}
