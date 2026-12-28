// OpenJDK 25 compiler fixture: test/langtools/tools/javac/NestedDuplicateLabels.java
class Compilebed2855e4d25Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("NestedDuplicateLabels.out",
                "NestedDuplicateLabels.java:12:14: compiler.err.label.already.in.use: foo\n1 error\n");
        fixture("NestedDuplicateLabels.java",
                "\n\n\n\n\n\n\n\n\nclass NestedDuplicateLabels {\n    void method() {\n    foo: { { foo: {} } }\n    }\n}\n");
        checkCompile(true, "NestedDuplicateLabels.out", "-XDrawDiagnostics", "NestedDuplicateLabels.java");
    }
}
