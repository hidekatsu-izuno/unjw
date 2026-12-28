// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/funcInterfaces/LambdaTest1_neg3.java
class Compile1bc78172bd63Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/funcInterfaces");
        fixture("LambdaTest1_neg3.out",
                "LambdaTest1_neg3.java:14:26: compiler.err.cant.ref.non.effectively.final.var: n, (compiler.misc.lambda)\n1 error\n");
        fixture("LambdaTest1_neg3.java",
                "\n\n\n\n\n\n\n\npublic class LambdaTest1_neg3 {\n    void method() {\n        int n = 2; //effectively final variable\n        ((Runnable)\n            ()-> {\n                int n2 = n; //inside lambda accessing effectively final variable;\n            }\n        ).run();\n        n++; //compile error if n is modified\n    }\n}\n");
        checkCompile(true, "LambdaTest1_neg3.out", "-XDrawDiagnostics", "LambdaTest1_neg3.java");
    }
}
