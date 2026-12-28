// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InconsistentInheritedSignature.java
class Compilea6375c50016eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InconsistentInheritedSignature.out",
                "InconsistentInheritedSignature.java:17:1: compiler.err.types.incompatible: I2, I1, (compiler.misc.incompatible.diff.ret: f, )\n1 error\n");
        fixture("InconsistentInheritedSignature.java",
                "\n\n\n\n\n\n\n\n\ninterface I1{\n  int f();\n}\ninterface I2 {\n  void f() ;\n}\n// error: Return types conflict.\ninterface InconsistentInheritedSignature extends I1,I2 { }\n");
        checkCompile(true, "InconsistentInheritedSignature.out", "-XDrawDiagnostics", "InconsistentInheritedSignature.java");
    }
}
