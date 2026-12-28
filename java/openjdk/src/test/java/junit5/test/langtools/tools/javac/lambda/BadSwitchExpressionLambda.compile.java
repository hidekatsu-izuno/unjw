// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadSwitchExpressionLambda.java
class Compiled9796e2d4523Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadSwitchExpressionLambda.out",
                "BadSwitchExpressionLambda.java:19:26: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.switch.expression.target.cant.be.void))\nBadSwitchExpressionLambda.java:21:9: compiler.err.cant.apply.symbol: kindname.method, r, BadSwitchExpressionLambda.SAM, @11, kindname.class, BadSwitchExpressionLambda, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.switch.expression.target.cant.be.void)))\nBadSwitchExpressionLambda.java:22:16: compiler.err.prob.found.req: (compiler.misc.unexpected.ret.val)\n3 errors\n");
        fixture("BadSwitchExpressionLambda.java",
                "\n\n\n\n\n\n\nclass BadSwitchExpressionLambda {\n\n    interface SAM {\n        void invoke();\n    }\n\n    public static void m() {}\n    public static void r(SAM sam) {}\n\n    void test(int i) {\n        SAM sam1 = () -> m(); //ok\n        SAM sam2 = () -> switch (i) { case 0 -> m(); default -> m(); }; //not ok\n        r(() -> m()); //ok\n        r(() -> switch (i) { case 0 -> m(); default -> m(); }); //not ok\n        return switch (i) { case 0 -> m(); default -> m(); }; //not ok\n    }\n}\n");
        checkCompile(true, "BadSwitchExpressionLambda.out", "-XDrawDiagnostics", "BadSwitchExpressionLambda.java");
    }
}
