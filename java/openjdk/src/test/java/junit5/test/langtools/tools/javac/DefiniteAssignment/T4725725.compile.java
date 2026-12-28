// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/T4725725.java
class Compile49c69b1a1286Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("T4725725.out",
                "T4725725.java:13:21: compiler.err.var.might.not.have.been.initialized: x\n1 error\n");
        fixture("T4725725.java",
                "\n\n\n\n\n\n\n\n\nclass T4725725 {\n    final int x;\n    final Object o = new Object() {\n            int y = x; // error: x not DA\n        };\n    {\n        x = 12;\n    }\n}\n");
        checkCompile(true, "T4725725.out", "-XDrawDiagnostics", "T4725725.java");
    }
}
