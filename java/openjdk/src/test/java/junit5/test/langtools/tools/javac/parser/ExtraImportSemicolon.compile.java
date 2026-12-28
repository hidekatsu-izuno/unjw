// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/ExtraImportSemicolon.java
class Compilead05fcecacf1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser");
        fixture("ExtraImportSemicolon.out1",
                "ExtraImportSemicolon.java:9:22: compiler.err.extraneous.semicolon\n1 error\n");
        fixture("ExtraImportSemicolon.java",
                "\n\n\n\n\n\n\n\nimport java.util.Map;;      // NOTE: extra semicolon\nimport java.util.Set;\n\nclass ExtraImportSemicolon {\n}\n");
        fixture("ExtraImportSemicolon.out2",
                "ExtraImportSemicolon.java:9:22: compiler.warn.extraneous.semicolon\n1 warning\n");
        checkCompile(true, "ExtraImportSemicolon.out1", "-XDrawDiagnostics", "ExtraImportSemicolon.java");
        checkCompile(false, "ExtraImportSemicolon.out2", "--release", "20", "-XDrawDiagnostics", "ExtraImportSemicolon.java");
    }
}
