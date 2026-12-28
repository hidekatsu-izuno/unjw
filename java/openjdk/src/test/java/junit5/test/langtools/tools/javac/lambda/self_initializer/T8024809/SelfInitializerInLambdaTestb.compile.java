// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/self_initializer/T8024809/SelfInitializerInLambdaTestb.java
class Compileaf4c9b692784Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/self_initializer/T8024809");
        fixture("SelfInitializerInLambdaTestb.out",
                "SelfInitializerInLambdaTestb.java:12:49: compiler.err.var.might.not.have.been.initialized: r1\nSelfInitializerInLambdaTestb.java:15:37: compiler.err.var.might.not.have.been.initialized: r1\n2 errors\n");
        fixture("SelfInitializerInLambdaTestb.java",
                "\n\n\n\n\n\n\npublic class SelfInitializerInLambdaTestb {\n\n    final Runnable r1;\n\n    final Runnable r2 = ()-> System.out.println(r1);\n\n    SelfInitializerInLambdaTestb() {\n        r1 = ()->System.out.println(r1);\n    }\n}\n");
        checkCompile(true, "SelfInitializerInLambdaTestb.out", "-XDrawDiagnostics", "SelfInitializerInLambdaTestb.java");
    }
}
