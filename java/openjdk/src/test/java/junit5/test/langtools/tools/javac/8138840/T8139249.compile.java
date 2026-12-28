// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8138840/T8139249.java
class Compile1802c0d7d4d9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8138840");
        fixture("T8139249.out",
                "T8139249.java:11:20: compiler.err.operator.cant.be.applied: ~, float\n1 error\n");
        fixture("T8139249.java",
                "\n\n\n\n\n\n\n\nclass T8139249 {\n    void test(float f2) {\n        float f1 = ~f2;\n    }\n}\n");
        checkCompile(true, "T8139249.out", "-XDrawDiagnostics", "T8139249.java");
    }
}
