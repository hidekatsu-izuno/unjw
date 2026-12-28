// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4721062a.java
class Compile6a05bc17bfbdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4721062a.out",
                "T4721062a.java:14:13: compiler.err.var.might.not.have.been.initialized: i\n1 error\n");
        fixture("T4721062a.java",
                "\n\n\n\n\n\n\n\n\nclass T4721062a {\n    final int i;\n    T4721062a() {\n        if (true)\n            return;\n        i = 1;\n    }\n}\n");
        checkCompile(true, "T4721062a.out", "-XDrawDiagnostics", "T4721062a.java");
    }
}
