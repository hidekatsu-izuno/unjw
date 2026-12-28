// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8153884/T8153884.java
class Compile53e87205097bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8153884");
        fixture("T8153884.out",
                "T8153884.java:10:32: compiler.err.prob.found.req: (compiler.misc.stat.expr.expected)\n1 error\n");
        fixture("T8153884.java",
                "\n\n\n\n\n\n\nclass T8153884 {\n    void test() {\n        Runnable r = () -> (foo());\n    }\n\n    void foo() { }\n}\n");
        checkCompile(true, "T8153884.out", "-XDrawDiagnostics", "T8153884.java");
    }
}
