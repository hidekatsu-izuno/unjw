// OpenJDK 25 compiler fixture: test/langtools/tools/javac/BadHexConstant.java
class Compilec479261a5ce3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("BadHexConstant.out",
                "BadHexConstant.java:12:14: compiler.err.invalid.hex.number\n1 error\n");
        fixture("BadHexConstant.java",
                "\n\n\n\n\n\n\n\n\npublic\nclass BadHexConstant {\n    long i = 0xL;\n}\n");
        checkCompile(true, "BadHexConstant.out", "-XDrawDiagnostics", "BadHexConstant.java");
    }
}
