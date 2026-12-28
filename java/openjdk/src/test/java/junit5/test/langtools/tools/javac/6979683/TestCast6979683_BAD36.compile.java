// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6979683/TestCast6979683_BAD36.java
class Compile961ac8d728e6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6979683");
        fixture("TestCast6979683_BAD36.java.errlog",
                "TestCast6979683_BAD36.java:13:58: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Comparable<java.lang.Integer>, int)\n1 error\n");
        fixture("TestCast6979683_BAD36.java",
                "\n\n\n\n\n\n\n\n\npublic class TestCast6979683_BAD36 {\n    //...\n    //...\n    static int iconvBAD2(Comparable<Integer> o) { return o; } //BAD: cast needed\n    //...\n    //...\n    //...\n}\n");
        checkCompile(true, "TestCast6979683_BAD36.java.errlog", "-XDrawDiagnostics", "TestCast6979683_BAD36.java");
    }
}
