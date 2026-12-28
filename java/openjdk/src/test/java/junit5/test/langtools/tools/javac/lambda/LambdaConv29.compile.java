// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv29.java
class Compileca300170f25dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv29.out",
                "LambdaConv29.java:14:24: compiler.warn.potential.lambda.found\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("LambdaConv29.java",
                "\n\n\n\n\n\n\nclass LambdaConv29 {\n\n    interface SAM {\n        void m();\n    }\n\n    SAM s1 = new SAM() { public void m() {} };\n}\n");
        checkCompile(true, "LambdaConv29.out", "-XDrawDiagnostics", "-Werror", "-XDfind=lambda", "LambdaConv29.java");
    }
}
