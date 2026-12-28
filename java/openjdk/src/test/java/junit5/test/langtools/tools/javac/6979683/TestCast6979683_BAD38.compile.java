// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6979683/TestCast6979683_BAD38.java
class Compilee1257b62f35cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6979683");
        fixture("TestCast6979683_BAD38.java.errlog",
                "TestCast6979683_BAD38.java:15:62: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Comparable<java.lang.Character>, float)\n1 error\n");
        fixture("TestCast6979683_BAD38.java",
                "\n\n\n\n\n\n\n\n\npublic class TestCast6979683_BAD38 {\n    //...\n    //...\n    //...\n    //...\n    static float cconvBAD1(Comparable<Character> o) { return o; } //BAD\n    //...\n}\n");
        checkCompile(true, "TestCast6979683_BAD38.java.errlog", "-XDrawDiagnostics", "TestCast6979683_BAD38.java");
    }
}
