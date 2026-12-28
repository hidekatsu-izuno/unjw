// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4718708.java
class Compile5775e177583dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4718708.out",
                "T4718708.java:14:13: compiler.err.var.might.be.assigned.in.loop: i\n1 error\n");
        fixture("T4718708.java",
                "\n\n\n\n\n\n\n\n\nclass T4718708 {\n    void f() {\n        final int i;\n        while (true) {\n            i = 3;\n            continue;\n        }\n    }\n}\n");
        checkCompile(true, "T4718708.out", "-XDrawDiagnostics", "T4718708.java");
    }
}
