// OpenJDK 25 compiler fixture: test/langtools/tools/javac/FloatingPointChanges/BadConstructorModifiers.java
class Compile136c59d2f03eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/FloatingPointChanges");
        fixture("BadConstructorModifiers.out",
                "BadConstructorModifiers.java:13:14: compiler.err.mod.not.allowed.here: strictfp\n1 error\n");
        fixture("BadConstructorModifiers.java",
                "\n\n\n\n\n\n\n\n\n\npublic class BadConstructorModifiers {\n\n    strictfp BadConstructorModifiers (double abra) { }\n\n}\n");
        checkCompile(true, "BadConstructorModifiers.out", "-XDrawDiagnostics", "--release", "16", "BadConstructorModifiers.java");
        checkCompile(true, "BadConstructorModifiers.out", "-XDrawDiagnostics", "-Xlint:-strictfp", "BadConstructorModifiers.java");
    }
}
