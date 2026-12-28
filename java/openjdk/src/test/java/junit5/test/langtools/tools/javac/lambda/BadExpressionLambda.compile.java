// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadExpressionLambda.java
class Compile4f9e82beb5c8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadExpressionLambda.out",
                "BadExpressionLambda.java:19:31: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.conditional.target.cant.be.void))\n1 error\n");
        fixture("BadExpressionLambda.java",
                "\n\n\n\n\n\n\n\nclass BadExpressionLambda {\n\n    interface SAM {\n        void invoke();\n    }\n\n    public static void m() {}\n\n    void test() {\n        SAM sam1 = () -> m(); //ok\n        SAM sam2 = () -> true ? m() : m(); //not ok\n    }\n}\n");
        checkCompile(true, "BadExpressionLambda.out", "-XDrawDiagnostics", "BadExpressionLambda.java");
    }
}
