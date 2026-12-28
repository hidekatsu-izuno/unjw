// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/T8042759/ImplicitLambdaConsideredForApplicabilityTest.java
class Compile7c062f78a6d2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/T8042759");
        fixture("ImplicitLambdaConsideredForApplicabilityTest.out",
                "ImplicitLambdaConsideredForApplicabilityTest.java:26:9: compiler.err.ref.ambiguous: foo, kindname.method, foo(ImplicitLambdaConsideredForApplicabilityTest.A), ImplicitLambdaConsideredForApplicabilityTest, kindname.method, foo(ImplicitLambdaConsideredForApplicabilityTest.C), ImplicitLambdaConsideredForApplicabilityTest\n1 error\n");
        fixture("ImplicitLambdaConsideredForApplicabilityTest.java",
                "\n\n\n\n\n\n\nabstract class ImplicitLambdaConsideredForApplicabilityTest {\n    interface A {\n        B m(int a, int b);\n    }\n\n    interface C {\n        String m(int a, int b);\n    }\n\n    interface B {\n        int m(int c);\n    }\n\n    abstract void foo(A a);\n\n    abstract void foo(C c);\n\n    void bar() {\n        foo((int a, int b) -> {\n            if(a < b)\n                return c -> 0;\n            else\n                return c -> 0;\n        });\n    }\n}\n");
        checkCompile(true, "ImplicitLambdaConsideredForApplicabilityTest.out", "-XDrawDiagnostics", "ImplicitLambdaConsideredForApplicabilityTest.java");
    }
}
