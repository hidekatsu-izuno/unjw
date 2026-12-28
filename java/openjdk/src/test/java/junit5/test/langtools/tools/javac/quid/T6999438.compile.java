// OpenJDK 25 compiler fixture: test/langtools/tools/javac/quid/T6999438.java
class Compileb276731290e3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/quid");
        fixture("T6999438.out",
                "T6999438.java:8:9: compiler.err.illegal.char: #\n1 error\n");
        fixture("T6999438.java",
                "\n\n\n\n\n\nclass Test {\n    int #\"not supported\";\n}\n");
        checkCompile(true, "T6999438.out", "-XDrawDiagnostics", "T6999438.java");
    }
}
