// OpenJDK 25 compiler fixture: test/langtools/tools/javac/analyzer/LambdaWithMethod.java
class Compiledaa01639e4ffTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/analyzer");
        fixture("LambdaWithMethod.out",
                "LambdaWithMethod.java:9:28: compiler.warn.potential.lambda.found\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("LambdaWithMethod.java",
                "\n\n\n\n\n\npublic class LambdaWithMethod {\n    public static void run(Runnable r) {\n        run(new Runnable() {\n            public void run() {\n                put(get());\n            }\n        });\n    }\n    private static String get() { return null; }\n    private static void put(String i) {}\n}\n");
        checkCompile(true, "LambdaWithMethod.out", "-Werror", "-XDrawDiagnostics", "-XDfind=lambda", "LambdaWithMethod.java");
    }
}
