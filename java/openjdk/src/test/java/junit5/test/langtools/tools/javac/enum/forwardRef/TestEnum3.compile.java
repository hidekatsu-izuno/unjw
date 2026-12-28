// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/TestEnum3.java
class Compilec590c9ed7672Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("TestEnum3.out",
                "TestEnum3.java:13:34: compiler.err.illegal.enum.static.ref\n1 error\n");
        fixture("TestEnum3.java",
                "\n\n\n\n\n\n\n\nenum TestEnum {\n    BAR,\n    QUX,\n    BAZ {\n        private final String x = X;\n    };\n    static String X = \"X\";\n}\n");
        checkCompile(true, "TestEnum3.out", "-XDrawDiagnostics", "TestEnum3.java");
    }
}
