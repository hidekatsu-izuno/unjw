// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6979683/TestCast6979683_BAD34.java
class Compile8fa57ff083eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6979683");
        fixture("TestCast6979683_BAD34.java.errlog",
                "TestCast6979683_BAD34.java:11:49: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Number, boolean)\n1 error\n");
        fixture("TestCast6979683_BAD34.java",
                "\n\n\n\n\n\n\n\n\npublic class TestCast6979683_BAD34 {\n    static boolean zconvBAD1(Number o) { return o; } //BAD\n    //...\n    //...\n    //...\n    //...\n    //...\n}\n");
        checkCompile(true, "TestCast6979683_BAD34.java.errlog", "-XDrawDiagnostics", "TestCast6979683_BAD34.java");
    }
}
