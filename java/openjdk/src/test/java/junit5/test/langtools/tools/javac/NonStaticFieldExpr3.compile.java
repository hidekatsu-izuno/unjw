// OpenJDK 25 compiler fixture: test/langtools/tools/javac/NonStaticFieldExpr3.java
class Compiledc03dcc3351cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("NonStaticFieldExpr3.out",
                "NonStaticFieldExpr3.java:14:30: compiler.err.non-static.cant.be.ref: kindname.variable, x\n1 error\n");
        fixture("NonStaticFieldExpr3.java",
                "\n\n\n\n\n\n\n\nclass NonStaticFieldExpr3 {\n  public int x;\n}\n\nclass Subclass extends NonStaticFieldExpr3 {\n  int a = NonStaticFieldExpr3.x;      // SHOULD BE ERROR\n}\n");
        checkCompile(true, "NonStaticFieldExpr3.out", "-XDrawDiagnostics", "NonStaticFieldExpr3.java");
    }
}
