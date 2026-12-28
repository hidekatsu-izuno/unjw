// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4848619/T4848619a.java
class Compilefa9b80a66e7dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T4848619");
        fixture("T4848619a.out",
                "T4848619a.java:11:37: compiler.err.illegal.self.ref\n1 error\n");
        fixture("T4848619a.java",
                "\n\n\n\n\n\n\n\npublic class T4848619a {\n    static void m() { System.err.println(X); };\n    private static final String X = X;\n}\n");
        checkCompile(true, "T4848619a.out", "-XDrawDiagnostics", "T4848619a.java");
    }
}
