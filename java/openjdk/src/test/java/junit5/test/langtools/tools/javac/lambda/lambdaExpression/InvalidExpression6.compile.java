// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/InvalidExpression6.java
class Compile6033a1abd2d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("InvalidExpression6.out",
                "InvalidExpression6.java:16:30: compiler.err.break.outside.switch.loop\nInvalidExpression6.java:17:26: compiler.err.cont.outside.loop\n2 errors\n");
        fixture("InvalidExpression6.java",
                "\n\n\n\n\n\n\n\npublic class InvalidExpression6 {\n\n    interface SAM {\n        void m(int i);\n    }\n\n    void test() {\n        SAM s = (int n) -> { break; }; //break not allowed\n        s = (int n) -> { continue; }; //continue not allowed\n    }\n}\n");
        checkCompile(true, "InvalidExpression6.out", "-XDrawDiagnostics", "InvalidExpression6.java");
    }
}
