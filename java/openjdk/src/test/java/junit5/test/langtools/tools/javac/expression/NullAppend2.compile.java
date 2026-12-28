// OpenJDK 25 compiler fixture: test/langtools/tools/javac/expression/NullAppend2.java
class Compile90b7d5e32981Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/expression");
        fixture("NullAppend2.out",
                "NullAppend2.java:10:21: compiler.err.operator.cant.be.applied.1: +, compiler.misc.type.null, int\n1 error\n");
        fixture("NullAppend2.java",
                "\n\n\n\n\n\n\n\nclass NullAppend2 {{\n    String s = null + 1;\n}}\n");
        checkCompile(true, "NullAppend2.out", "-XDrawDiagnostics", "NullAppend2.java");
    }
}
