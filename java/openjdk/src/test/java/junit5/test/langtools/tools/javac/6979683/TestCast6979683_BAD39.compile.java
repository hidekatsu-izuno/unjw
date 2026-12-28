// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6979683/TestCast6979683_BAD39.java
class Compiled07675fdd15eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6979683");
        fixture("TestCast6979683_BAD39.java.errlog",
                "TestCast6979683_BAD39.java:16:53: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Number, char)\n1 error\n");
        fixture("TestCast6979683_BAD39.java",
                "\n\n\n\n\n\n\n\n\npublic class TestCast6979683_BAD39 {\n    //...\n    //...\n    //...\n    //...\n    //...\n    static float cconvBAD2(Number o) { return (char)o; } //BAD\n}\n");
        checkCompile(true, "TestCast6979683_BAD39.java.errlog", "-XDrawDiagnostics", "TestCast6979683_BAD39.java");
    }
}
