// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/funcInterfaces/LambdaTest1_neg1.java
class Compilea30cf8e9f7ccTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/funcInterfaces");
        fixture("LambdaTest1_neg1.out",
                "LambdaTest1_neg1.java:13:60: compiler.err.not.stmt\nLambdaTest1_neg1.java:13:65: compiler.err.expected: ';'\n2 errors\n");
        fixture("LambdaTest1_neg1.java",
                "\n\n\n\n\n\n\n\nimport java.util.Comparator;\n\npublic class LambdaTest1_neg1 {\n    void method() {\n        Comparator<Number> c = (Number n1, Number n2) -> { 42; } //compile error, not a statement\n    }\n}\n");
        checkCompile(true, "LambdaTest1_neg1.out", "-XDrawDiagnostics", "LambdaTest1_neg1.java");
    }
}
