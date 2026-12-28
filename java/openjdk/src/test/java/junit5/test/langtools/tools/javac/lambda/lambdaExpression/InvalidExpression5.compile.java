// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/InvalidExpression5.java
class Compile06c8ffbbbbc6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("InvalidExpression5.out",
                "InvalidExpression5.java:12:20: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\n1 error\n");
        fixture("InvalidExpression5.java",
                "\n\n\n\n\n\n\n\npublic class InvalidExpression5 {\n\n    void test() {\n        Object o = (int n) -> { }; // Invalid target type\n    }\n}\n");
        checkCompile(true, "InvalidExpression5.out", "-XDrawDiagnostics", "InvalidExpression5.java");
    }
}
