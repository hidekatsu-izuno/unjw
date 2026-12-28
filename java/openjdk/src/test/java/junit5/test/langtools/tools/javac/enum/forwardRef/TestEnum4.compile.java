// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/TestEnum4.java
class Compile901a67ef3731Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("TestEnum4.out",
                "TestEnum4.java:14:24: compiler.err.illegal.enum.static.ref\n1 error\n");
        fixture("TestEnum4.java",
                "\n\n\n\n\n\n\n\nenum TestEnum {\n    BAR,\n    QUX,\n    BAZ;\n    static String X = \"X\";\n    private String y = X;\n}\n");
        checkCompile(true, "TestEnum4.out", "-XDrawDiagnostics", "TestEnum4.java");
    }
}
