// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Parens1.java
class Compileadf815fddac6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("Parens1.out",
                "Parens1.java:12:20: compiler.err.illegal.parenthesized.expression\n1 error\n");
        fixture("Parens1.java",
                "\n\n\n\n\n\n\n\n\nclass Parens1 {\n    void f() {\n        String s = (Integer).toString(123);\n    }\n}\n");
        checkCompile(true, "Parens1.out", "-XDrawDiagnostics", "Parens1.java");
    }
}
