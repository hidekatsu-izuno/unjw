// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8138840/T8139243.java
class Compile209c2c1ba3adTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8138840");
        fixture("T8139243.out",
                "T8139243.java:12:11: compiler.err.operator.cant.be.applied.1: +, java.lang.String, void\n1 error\n");
        fixture("T8139243.java",
                "\n\n\n\n\n\n\n\nclass T8139243 {\n\n    void test(String s) {\n        s += m(); // compile time error\n    }\n\n    void m() { }\n}\n");
        checkCompile(true, "T8139243.out", "-XDrawDiagnostics", "T8139243.java");
    }
}
