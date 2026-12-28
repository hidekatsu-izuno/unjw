// OpenJDK 25 compiler fixture: test/langtools/tools/javac/EOI.java
class Compileda1572f0e6d3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("EOI.out",
                "EOI.java:11:1: compiler.err.premature.eof\n1 error\n");
        fixture("EOI.java",
                "\n\n\n\n\n\n\n\n\nclass foobar\u001a {}\nfoobar\u001a\n");
        checkCompile(true, "EOI.out", "-XDrawDiagnostics", "EOI.java");
    }
}
