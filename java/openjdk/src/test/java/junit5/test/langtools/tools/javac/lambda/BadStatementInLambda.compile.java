// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadStatementInLambda.java
class Compile08ce178a4becTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadStatementInLambda.out",
                "BadStatementInLambda.java:16:21: compiler.err.not.stmt\nBadStatementInLambda.java:17:21: compiler.err.not.stmt\nBadStatementInLambda.java:18:23: compiler.err.not.stmt\n3 errors\n");
        fixture("BadStatementInLambda.java",
                "\n\n\n\n\n\n\n\n\nclass BadStatementInLambda {\n\n    interface SAM{\n        Object m();\n    }\n\n    SAM t1 = ()-> { null; };\n    SAM t2 = ()-> { 1; };\n    SAM t3 = ()-> { 1 + 5; };\n}\n");
        checkCompile(true, "BadStatementInLambda.out", "-XDrawDiagnostics", "BadStatementInLambda.java");
    }
}
