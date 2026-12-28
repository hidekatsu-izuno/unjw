// OpenJDK 25 compiler fixture: test/langtools/tools/javac/expression/IllegalParenthesis.java
class Compile5be2f382623eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/expression");
        fixture("IllegalParenthesis.out",
                "IllegalParenthesis.java:12:16: compiler.err.illegal.parenthesized.expression\nIllegalParenthesis.java:14:26: compiler.err.illegal.parenthesized.expression\n2 errors\n");
        fixture("IllegalParenthesis.java",
                "\n\n\n\n\n\n\n\nimport java.time.LocalDate;\n\nclass IllegalParenthesis {\n    String s = (Integer).toString(123);\n    void f(){\n        LocalDate date = (LocalDate).now();\n    }\n}\n");
        checkCompile(true, "IllegalParenthesis.out", "-XDrawDiagnostics", "IllegalParenthesis.java");
    }
}
