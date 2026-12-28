// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/TestEnum5.java
class Compile02978f4ecf6aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("TestEnum5.out",
                "TestEnum5.java:15:20: compiler.err.illegal.enum.static.ref\n1 error\n");
        fixture("TestEnum5.java",
                "\n\n\n\n\n\n\n\nenum TestEnum {\n    BAR,\n    QUX,\n    BAZ;\n    static String X = \"X\";\n    TestEnum() {\n        String y = X;\n    }\n}\n");
        checkCompile(true, "TestEnum5.out", "-XDrawDiagnostics", "TestEnum5.java");
    }
}
