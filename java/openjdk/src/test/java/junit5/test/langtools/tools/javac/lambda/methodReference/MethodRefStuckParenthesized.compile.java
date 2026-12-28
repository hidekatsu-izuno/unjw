// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodRefStuckParenthesized.java
class Compileafbf441d6bb3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodRefStuckParenthesized.out",
                "MethodRefStuckParenthesized.java:25:5: compiler.err.cant.apply.symbol: kindname.method, f, MethodRefStuckParenthesized.I, MethodRefStuckParenthesized.J, kindname.class, MethodRefStuckParenthesized, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.infer.no.conforming.instance.exists: X, MethodRefStuckParenthesized.J, MethodRefStuckParenthesized.I))\n1 error\n");
        fixture("MethodRefStuckParenthesized.java",
                "\n\n\n\n\n\n\npublic abstract class MethodRefStuckParenthesized {\n\n  interface I {\n    String v();\n  }\n\n  interface J {\n    String v();\n  }\n\n  abstract String v();\n\n  abstract void f(I v);\n\n  abstract <X extends J> J g(X x);\n\n  void test() {\n    f(g((this::v)));\n  }\n}\n");
        checkCompile(true, "MethodRefStuckParenthesized.out", "-XDrawDiagnostics", "MethodRefStuckParenthesized.java");
    }
}
