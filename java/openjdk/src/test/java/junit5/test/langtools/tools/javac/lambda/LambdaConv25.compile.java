// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv25.java
class Compile7094f34f3307Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv25.out",
                "LambdaConv25.java:19:15: compiler.err.prob.found.req: (compiler.misc.invalid.generic.lambda.target: ()void, kindname.interface, LambdaConv25.C)\n1 error\n");
        fixture("LambdaConv25.java",
                "\n\n\n\n\nclass LambdaConv25 {\n\n    interface A {\n        <X> void m();\n    }\n\n    interface B {\n        <X> void m();\n    }\n\n    interface C extends A, B { }\n\n    void test() {\n        C c = ()->{}; //should fail\n    }\n}\n");
        checkCompile(true, "LambdaConv25.out", "-XDrawDiagnostics", "LambdaConv25.java");
    }
}
