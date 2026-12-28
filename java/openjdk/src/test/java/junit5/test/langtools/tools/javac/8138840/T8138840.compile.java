// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8138840/T8138840.java
class Compile7726aed80806Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8138840");
        fixture("T8138840.out",
                "T8138840.java:10:22: compiler.err.operator.cant.be.applied.1: &, int, double\n1 error\n");
        fixture("T8138840.java",
                "\n\n\n\n\n\n\nclass T8138840 {\n    void test(int x, double d) {\n        Object o = x & d;\n    }\n}\n");
        checkCompile(true, "T8138840.out", "-XDrawDiagnostics", "T8138840.java");
    }
}
