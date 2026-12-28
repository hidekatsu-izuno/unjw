// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/funcInterfaces/LambdaTest1_neg2.java
class Compile013afcc416e4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/funcInterfaces");
        fixture("LambdaTest1_neg2.out",
                "LambdaTest1_neg2.java:13:28: compiler.err.non-static.cant.be.ref: kindname.variable, this\n1 error\n");
        fixture("LambdaTest1_neg2.java",
                "\n\n\n\n\n\n\n\npublic class LambdaTest1_neg2 {\n    static void method() {\n        ((Runnable)\n            ()-> {\n                Object o = this; //use \"this\" inside lambda expression which is inside a static method, not allowed\n            }\n        ).run();\n    }\n}\n");
        checkCompile(true, "LambdaTest1_neg2.out", "-XDrawDiagnostics", "LambdaTest1_neg2.java");
    }
}
