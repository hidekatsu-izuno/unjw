// OpenJDK 25 compiler fixture: test/langtools/tools/javac/7102515/T7102515.java
class Compile46ccc2c98b39Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/7102515");
        fixture("T7102515.out",
                "T7102515.java:9:41: compiler.err.operator.cant.be.applied.1: +, T7102515, T7102515\nT7102515.java:10:32: compiler.err.operator.cant.be.applied: ++, T7102515\n2 errors\n");
        fixture("T7102515.java",
                "\n\n\n\n\n\n\nclass T7102515 {\n    T7102515 badBinary = new T7102515() + new T7102515();\n    Object badUnary = badBinary++;\n}\n");
        checkCompile(true, "T7102515.out", "-XDrawDiagnostics", "T7102515.java");
    }
}
