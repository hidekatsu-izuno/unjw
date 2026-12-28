// OpenJDK 25 compiler fixture: test/langtools/tools/javac/FinallyWarn.java
class Compile61602e6d6e11Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("FinallyWarn.out",
                "FinallyWarn.java:16:9: compiler.warn.finally.cannot.complete\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("FinallyWarn.java",
                "\n\n\n\n\n\n\n\n\n\nclass FinallyWarn {\n    void f() {\n        try {\n        } finally {\n            return;\n        }\n    }\n}\n");
        checkCompile(true, "FinallyWarn.out", "-XDrawDiagnostics", "-Xlint:finally", "-Werror", "FinallyWarn.java");
        checkCompile(false, null, "-Werror", "FinallyWarn.java");
    }
}
