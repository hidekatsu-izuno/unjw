// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Parens2.java
class Compile0ee2411029b1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("Parens2.out",
                "Parens2.java:13:9: compiler.err.not.stmt\n1 error\n");
        fixture("Parens2.java",
                "\n\n\n\n\n\n\n\n\nclass Parens2 {\n    void f() {\n        int i;\n        (i = 2);\n    }\n}\n");
        checkCompile(true, "Parens2.out", "-XDrawDiagnostics", "Parens2.java");
    }
}
