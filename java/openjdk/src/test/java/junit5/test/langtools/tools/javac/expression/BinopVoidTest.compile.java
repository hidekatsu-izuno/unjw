// OpenJDK 25 compiler fixture: test/langtools/tools/javac/expression/BinopVoidTest.java
class Compile1d57b4dc0293Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/expression");
        fixture("BinopVoidTest.out",
                "BinopVoidTest.java:11:21: compiler.err.void.not.allowed.here\nBinopVoidTest.java:12:16: compiler.err.void.not.allowed.here\nBinopVoidTest.java:13:16: compiler.err.void.not.allowed.here\nBinopVoidTest.java:13:24: compiler.err.void.not.allowed.here\n4 errors\n");
        fixture("BinopVoidTest.java",
                "\n\n\n\n\n\n\n\nclass BinopVoidTest {\n    void foo() {}\n    int x = 10 + foo();\n    int y = foo() + 10;\n    int z = foo() + foo();\n}\n");
        checkCompile(true, "BinopVoidTest.out", "-XDrawDiagnostics", "BinopVoidTest.java");
    }
}
