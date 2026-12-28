// OpenJDK 25 compiler fixture: test/langtools/tools/javac/expression/NullAppend.java
class Compilecd4a8a7590bcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/expression");
        fixture("NullAppend.out",
                "NullAppend.java:11:21: compiler.err.operator.cant.be.applied.1: +, compiler.misc.type.null, compiler.misc.type.null\n1 error\n");
        fixture("NullAppend.java",
                "\n\n\n\n\n\n\n\n\nclass NullAppend {{\n    String s = null + null;\n}}\n");
        checkCompile(true, "NullAppend.out", "-XDrawDiagnostics", "NullAppend.java");
    }
}
