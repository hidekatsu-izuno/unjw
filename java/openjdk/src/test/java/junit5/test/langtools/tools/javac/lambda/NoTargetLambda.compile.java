// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/NoTargetLambda.java
class Compile51210f16e649Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("NoTargetLambda.out",
                "NoTargetLambda.java:10:19: compiler.err.unexpected.lambda\n1 error\n");
        fixture("NoTargetLambda.java",
                "\n\n\n\n\n\n\npublic class NoTargetLambda {\n    private void t(boolean b) {\n        (b ? \"\" : () -> { return null; }).toString();\n    }\n}\n");
        checkCompile(true, "NoTargetLambda.out", "-XDrawDiagnostics", "NoTargetLambda.java");
    }
}
