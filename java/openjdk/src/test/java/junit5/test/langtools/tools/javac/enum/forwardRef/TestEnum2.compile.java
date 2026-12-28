// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/forwardRef/TestEnum2.java
class Compile740aa06c822dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum/forwardRef");
        fixture("TestEnum2.out",
                "TestEnum2.java:13:36: compiler.err.illegal.enum.static.ref\nTestEnum2.java:14:36: compiler.err.illegal.enum.static.ref\n2 errors\n");
        fixture("TestEnum2.java",
                "\n\n\n\n\n\n\n\nenum TestEnum {\n    BAR,\n    QUX,\n    BAZ {\n        private final TestEnum a = BAR;\n        private final TestEnum b = QUX;\n    }\n}\n");
        checkCompile(true, "TestEnum2.out", "-XDrawDiagnostics", "TestEnum2.java");
    }
}
