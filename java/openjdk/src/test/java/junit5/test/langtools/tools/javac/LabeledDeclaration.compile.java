// OpenJDK 25 compiler fixture: test/langtools/tools/javac/LabeledDeclaration.java
class Compile982eea687082Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("LabeledDeclaration.out",
                "LabeledDeclaration.java:12:14: compiler.err.variable.not.allowed\n1 error\n");
        fixture("LabeledDeclaration.java",
                "\n\n\n\n\n\n\n\n\nclass LabeledDeclaration {\n    void method() {\n    foo: int i = 111;\n    }\n}\n");
        checkCompile(true, "LabeledDeclaration.out", "-XDrawDiagnostics", "LabeledDeclaration.java");
    }
}
