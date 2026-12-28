// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Parens3.java
class Compilec2acc8b1a44aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("Parens3.out",
                "Parens3.java:12:5: compiler.err.not.stmt\nParens3.java:12:10: compiler.err.expected: ';'\n2 errors\n");
        fixture("Parens3.java",
                "\n\n\n\n\n\n\n\n\nclass Parens3 {\n    void f() {\n    (foo): ;\n    }\n}\n");
        checkCompile(true, "Parens3.out", "-XDrawDiagnostics", "Parens3.java");
    }
}
