// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/InvalidExpression1.java
class Compileae37c82984d3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("InvalidExpression1.out",
                "InvalidExpression1.java:14:59: compiler.err.not.stmt\nInvalidExpression1.java:15:68: compiler.err.expected: ';'\n2 errors\n");
        fixture("InvalidExpression1.java",
                "\n\n\n\n\n\n\n\nimport java.util.Comparator;\n\npublic class InvalidExpression1 {\n\n    void test() {\n        Comparator<Number> c = (Number n1, Number n2)-> { 42; }; //not a statement\n        Comparator<Number> c = (Number n1, Number n2)-> { return 42 }; //\";\" expected\n    }\n}\n");
        checkCompile(true, "InvalidExpression1.out", "-XDrawDiagnostics", "InvalidExpression1.java");
    }
}
