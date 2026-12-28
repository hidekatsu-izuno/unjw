// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Dep.java
class Compilee10150f7b28dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Dep.out",
                "Dep.java:11:1: compiler.warn.missing.deprecated.annotation\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("Dep.java",
                "\n\n\n\n\n\n\n\n\n/** @deprecated */\nclass Dep {\n}\n");
        checkCompile(true, "Dep.out", "-XDrawDiagnostics", "-Xlint:dep-ann", "-Werror", "Dep.java");
    }
}
