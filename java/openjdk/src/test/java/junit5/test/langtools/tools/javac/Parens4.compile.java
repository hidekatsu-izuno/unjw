// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Parens4.java
class Compilec896ed94de60Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("Parens4.out",
                "Parens4.java:12:16: compiler.err.illegal.parenthesized.expression\n1 error\n");
        fixture("Parens4.java",
                "\n\n\n\n\n\n\n\n\nclass Parens4 {\n    Object f() {\n        return (java).util.Collections.EMPTY_LIST;\n    }\n}\n");
        checkCompile(true, "Parens4.out", "-XDrawDiagnostics", "Parens4.java");
    }
}
