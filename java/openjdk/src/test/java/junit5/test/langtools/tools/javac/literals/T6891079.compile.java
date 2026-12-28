// OpenJDK 25 compiler fixture: test/langtools/tools/javac/literals/T6891079.java
class Compile6b14e440961cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/literals");
        fixture("T6891079.out",
                "T6891079.java:8:14: compiler.err.invalid.binary.number\nT6891079.java:9:15: compiler.err.invalid.binary.number\nT6891079.java:10:14: compiler.err.invalid.hex.number\nT6891079.java:11:15: compiler.err.invalid.hex.number\n4 errors\n");
        fixture("T6891079.java",
                "\n\n\n\n\n\nclass Test {\n    int bi = 0B;\n    long bl = 0BL;\n    int xi = 0X;\n    long xl = 0XL;\n}\n");
        checkCompile(true, "T6891079.out", "-XDrawDiagnostics", "T6891079.java");
    }
}
