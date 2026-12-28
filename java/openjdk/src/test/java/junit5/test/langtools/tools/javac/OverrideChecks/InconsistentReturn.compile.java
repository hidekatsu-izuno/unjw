// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/InconsistentReturn.java
class Compile5ec514a9e2d3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("InconsistentReturn.out",
                "InconsistentReturn.java:17:1: compiler.err.types.incompatible: I2, I1, (compiler.misc.incompatible.diff.ret: f, )\n1 error\n");
        fixture("InconsistentReturn.java",
                "\n\n\n\n\n\n\n\n\ninterface I1{\n  int f();\n}\ninterface I2 {\n  void f() ;\n}\n// error: Return types conflict.\ninterface InconsistentReturn extends I1,I2 { }\n");
        checkCompile(true, "InconsistentReturn.out", "-XDrawDiagnostics", "InconsistentReturn.java");
    }
}
