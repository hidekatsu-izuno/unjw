// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/TripleQuote.java
class Compile2f9db65d5fbfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("TripleQuote.out",
                "TripleQuote.java:12:14: compiler.err.empty.char.lit\nTripleQuote.java:13:15: compiler.err.empty.char.lit\n2 errors\n");
        fixture("TripleQuote.java",
                "\n\n\n\n\n\n\n\n\npublic\nclass TripleQuote {\n    char c = '\\u0027';\n    char d = ''';\n}\n");
        checkCompile(true, "TripleQuote.out", "-XDrawDiagnostics", "TripleQuote.java");
    }
}
