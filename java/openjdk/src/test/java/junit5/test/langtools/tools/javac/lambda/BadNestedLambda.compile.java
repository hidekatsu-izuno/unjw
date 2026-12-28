// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadNestedLambda.java
class Compile8e340c1ad65dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadNestedLambda.out",
                "BadNestedLambda.java:9:35: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.not.a.functional.intf: void))\nBadNestedLambda.java:9:24: compiler.err.prob.found.req: (compiler.misc.incompatible.arg.types.in.lambda)\n2 errors\n");
        fixture("BadNestedLambda.java",
                "\n\n\n\n\n\nclass BadNestedLambda {\n    void test() {\n        Runnable add = (int x) -> (int y) -> x + y;\n    }\n}\n");
        checkCompile(true, "BadNestedLambda.out", "-XDrawDiagnostics", "BadNestedLambda.java");
    }
}
