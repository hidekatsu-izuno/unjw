// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/VoidLambdaParameter.java
class Compile114b5c05afebTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("VoidLambdaParameter.out",
                "VoidLambdaParameter.java:7:19: compiler.err.void.not.allowed.here\nVoidLambdaParameter.java:7:18: compiler.err.prob.found.req: (compiler.misc.incompatible.arg.types.in.lambda)\nVoidLambdaParameter.java:8:12: compiler.err.void.not.allowed.here\nVoidLambdaParameter.java:10:23: compiler.err.void.not.allowed.here\n4 errors\n");
        fixture("VoidLambdaParameter.java",
                "\n\n\n\n\npublic class VoidLambdaParameter {\n    Runnable r = (void v) -> { };\n    I i = (void v) -> { };\n    interface I {\n        public void v(void v);\n    }\n}\n");
        checkCompile(true, "VoidLambdaParameter.out", "-XDrawDiagnostics", "VoidLambdaParameter.java");
    }
}
