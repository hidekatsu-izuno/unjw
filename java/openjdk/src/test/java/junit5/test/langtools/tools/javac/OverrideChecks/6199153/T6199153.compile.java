// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/6199153/T6199153.java
class Compile9960abd35dbdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks/6199153");
        fixture("T6199153.out",
                "T6199153.java:18:21: compiler.warn.override.unchecked.thrown: (compiler.misc.cant.override: m(), T6199153.B, <T>m(), T6199153.A), java.io.IOException\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T6199153.java",
                "\n\n\n\n\n\n\n\nimport java.io.IOException;\n\nclass T6199153 {\n\n    static class A {\n        public <T extends IOException> void m() throws T {}\n    }\n\n    static class B extends A {\n        public void m() throws IOException {}\n    }\n}\n\n");
        checkCompile(true, "T6199153.out", "-Xlint", "-Werror", "-XDrawDiagnostics", "T6199153.java");
    }
}
