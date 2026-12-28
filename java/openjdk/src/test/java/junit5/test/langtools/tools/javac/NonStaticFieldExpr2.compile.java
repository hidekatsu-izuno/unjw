// OpenJDK 25 compiler fixture: test/langtools/tools/javac/NonStaticFieldExpr2.java
class Compile0bd346c45d65Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("NonStaticFieldExpr2.out",
                "NonStaticFieldExpr2.java:14:33: compiler.err.non-static.cant.be.ref: kindname.variable, x\n1 error\n");
        fixture("NonStaticFieldExpr2.java",
                "\n\n\n\n\n\n\n\nclass NonStaticFieldExpr2 {\n\n  public int x;\n\n  void foo () {\n     int z = NonStaticFieldExpr2.x;     // SHOULD BE ERROR\n  }\n}\n");
        checkCompile(true, "NonStaticFieldExpr2.out", "-XDrawDiagnostics", "NonStaticFieldExpr2.java");
    }
}
