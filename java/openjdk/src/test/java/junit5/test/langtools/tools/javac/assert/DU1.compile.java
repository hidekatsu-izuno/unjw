// OpenJDK 25 compiler fixture: test/langtools/tools/javac/assert/DU1.java
class Compilea3e5b0e1352bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/assert");
        fixture("DU1.out",
                "DU1.java:16:9: compiler.err.var.might.already.be.assigned: i\n1 error\n");
        fixture("DU1.java",
                "\n\n\n\n\n\n\n\nclass DU1 {\n    void f1() {\n        final int i;\n        try {\n            assert false : i=3;\n        } catch (AssertionError ae) {\n        }\n        i=4; // error\n    }\n}\n");
        checkCompile(true, "DU1.out", "-XDrawDiagnostics", "DU1.java");
    }
}
