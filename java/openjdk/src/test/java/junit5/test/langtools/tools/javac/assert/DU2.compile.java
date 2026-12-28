// OpenJDK 25 compiler fixture: test/langtools/tools/javac/assert/DU2.java
class Compile724736cd8925Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/assert");
        fixture("DU2.out",
                "DU2.java:14:9: compiler.err.var.might.already.be.assigned: i\n1 error\n");
        fixture("DU2.java",
                "\n\n\n\n\n\n\n\nclass DU2 {\n    void f1() {\n        final int i;\n        i=5;\n        assert false;\n        i=6; // error\n    }\n}\n");
        checkCompile(true, "DU2.out", "-XDrawDiagnostics", "DU2.java");
    }
}
