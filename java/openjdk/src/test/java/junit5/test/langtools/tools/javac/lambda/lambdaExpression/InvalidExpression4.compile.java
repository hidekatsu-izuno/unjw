// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/InvalidExpression4.java
class Compilea3592e900d7dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("InvalidExpression4.out",
                "InvalidExpression4.java:16:17: compiler.err.prob.found.req: (compiler.misc.incompatible.arg.types.in.lambda)\n1 error\n");
        fixture("InvalidExpression4.java",
                "\n\n\n\n\n\n\n\npublic class InvalidExpression4 {\n\n    interface SAM {\n        void m(int i);\n    }\n\n    void test() {\n        SAM s = (Integer i) -> { }; //parameters not match, boxing not allowed here\n    }\n}\n");
        checkCompile(true, "InvalidExpression4.out", "-XDrawDiagnostics", "InvalidExpression4.java");
    }
}
