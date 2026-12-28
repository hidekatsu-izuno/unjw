// OpenJDK 25 compiler fixture: test/langtools/tools/javac/analyzer/AnalyzersCheckSourceLevel.java
class Compile66604138d098Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/analyzer");
        fixture("AnalyzersCheckSourceLevel.out",
                "AnalyzersCheckSourceLevel.java:11:37: compiler.warn.potential.lambda.found\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("AnalyzersCheckSourceLevel.java",
                "\n\n\n\n\n\n\n\npublic class AnalyzersCheckSourceLevel {\n    void t() {\n        Runnable r = new Runnable() {\n            @Override public void run() {}\n        };\n    }\n}");
        checkCompile(true, "AnalyzersCheckSourceLevel.out", "-Werror", "-XDfind=lambda", "-XDrawDiagnostics", "AnalyzersCheckSourceLevel.java");
    }
}
