// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8255968/T8255968_1.java
class Compileef204012ee8bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8255968");
        fixture("T8255968_1.out",
                "T8255968_1.java:9:25: compiler.err.report.access: T8255968_1_Test(int), private, T8255968_1_Test\n1 error\n");
        fixture("T8255968_1.java",
                "\n\n\n\n\n\n\nclass T8255968_1 {\n    T8255968_1_Test c = new T8255968_1_Test(0);\n}\n\nclass T8255968_1_Test {\n    private T8255968_1_Test(int x) {}\n}\n");
        checkCompile(true, "T8255968_1.out", "-XDrawDiagnostics", "T8255968_1.java");
    }
}
