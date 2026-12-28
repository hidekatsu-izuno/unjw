// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaExprNotVoid.java
class Compilebcbb54239229Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaExprNotVoid.out",
                "LambdaExprNotVoid.java:14:21: compiler.err.prob.found.req: (compiler.misc.stat.expr.expected)\nLambdaExprNotVoid.java:15:21: compiler.err.prob.found.req: (compiler.misc.stat.expr.expected)\n2 errors\n");
        fixture("LambdaExprNotVoid.java",
                "\n\n\n\n\n\n\n\n\nclass LambdaExpr05 {\n\n    interface SAM { void foo(int i); }\n\n    SAM s1 = i -> i * 2;\n    SAM s2 = i -> 2 * i;\n}\n");
        checkCompile(true, "LambdaExprNotVoid.out", "-XDlambdaInferenceDiags=false", "-XDrawDiagnostics", "LambdaExprNotVoid.java");
    }
}
