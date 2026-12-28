// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6979683/TestCast6979683_BAD37.java
class Compile5a6adac0705bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6979683");
        fixture("TestCast6979683_BAD37.java.errlog",
                "TestCast6979683_BAD37.java:14:61: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Comparable<java.lang.Short>, int)\n1 error\n");
        fixture("TestCast6979683_BAD37.java",
                "\n\n\n\n\n\n\n\n\npublic class TestCast6979683_BAD37 {\n    //...\n    //...\n    //...\n    static int iconvBAD3(Comparable<Short> o) { return (int)o; } //BAD: wrong instance\n    //...\n    //...\n}\n");
        checkCompile(true, "TestCast6979683_BAD37.java.errlog", "-XDrawDiagnostics", "TestCast6979683_BAD37.java");
    }
}
