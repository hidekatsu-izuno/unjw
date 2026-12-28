// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8067792/T8067792.java
class Compileed046a6faaf6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8067792");
        fixture("T8067792.out",
                "T8067792.java:13:37: compiler.warn.potential.lambda.found\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T8067792.java",
                "\n\n\n\n\n\n\nimport java.util.stream.*;\nimport java.util.*;\n\nclass T8067792 {\n    void test(Stream<List<?>> sl) {\n        Runnable r = new Runnable() {\n            public void run() {\n                Stream<List<?>> constructor = sl.filter(c -> true);\n            }\n        };\n    }\n}\n");
        checkCompile(true, "T8067792.out", "-XDrawDiagnostics", "-Werror", "-XDfind=lambda", "T8067792.java");
    }
}
