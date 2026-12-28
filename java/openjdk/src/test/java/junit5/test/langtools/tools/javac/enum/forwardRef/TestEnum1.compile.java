// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/TestEnum1.java
class Compilef97358542f96Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("TestEnum1.out",
                "TestEnum1.java:11:39: compiler.err.illegal.enum.static.ref\nTestEnum1.java:12:40: compiler.err.illegal.enum.static.ref\n2 errors\n");
        fixture("TestEnum1.java",
                "\n\n\n\n\n\n\n\nenum TestEnum {\n    BAR {\n        private final TestEnum self = BAR;\n        private final TestEnum other = QUX;\n    },\n    QUX\n}\n");
        checkCompile(true, "TestEnum1.out", "-XDrawDiagnostics", "TestEnum1.java");
    }
}
