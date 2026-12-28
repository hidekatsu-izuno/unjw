// OpenJDK 25 compiler fixture: test/langtools/tools/javac/NonStaticFieldExpr1.java
class Compile9ccea77827fcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("NonStaticFieldExpr1.out",
                "NonStaticFieldExpr1.java:10:30: compiler.err.non-static.cant.be.ref: kindname.variable, x\n1 error\n");
        fixture("NonStaticFieldExpr1.java",
                "\n\n\n\n\n\n\nclass NonStaticFieldExpr1 {\n  public int x;\n  int y = NonStaticFieldExpr1.x;                // SHOULD BE ERROR\n}\n");
        checkCompile(true, "NonStaticFieldExpr1.out", "-XDrawDiagnostics", "NonStaticFieldExpr1.java");
    }
}
