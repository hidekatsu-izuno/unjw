// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6979683/TestCast6979683_BAD35.java
class Compile94a1516d335aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6979683");
        fixture("TestCast6979683_BAD35.java.errlog",
                "TestCast6979683_BAD35.java:12:45: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Number, int)\n1 error\n");
        fixture("TestCast6979683_BAD35.java",
                "\n\n\n\n\n\n\n\n\npublic class TestCast6979683_BAD35 {\n    //...\n    static int iconvBAD1(Number o) { return o; } //BAD: cast needed\n    //...\n    //...\n    //...\n    //...\n}\n");
        checkCompile(true, "TestCast6979683_BAD35.java.errlog", "-XDrawDiagnostics", "TestCast6979683_BAD35.java");
    }
}
