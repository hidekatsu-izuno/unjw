// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaExpr10.java
class Compile3b327781956eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaExpr10.out",
                "LambdaExpr10.java:18:28: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nLambdaExpr10.java:19:32: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nLambdaExpr10.java:23:40: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nLambdaExpr10.java:24:46: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nLambdaExpr10.java:28:29: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nLambdaExpr10.java:29:33: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nLambdaExpr10.java:33:35: compiler.err.prob.found.req: (compiler.misc.stat.expr.expected)\nLambdaExpr10.java:34:49: compiler.err.prob.found.req: (compiler.misc.stat.expr.expected)\n8 errors\n");
        fixture("LambdaExpr10.java",
                "\n\n\n\n\n\n\n\nclass LambdaExpr10 {\n\n    interface Block<T> {\n       void m(T t);\n    }\n\n    void apply(Object[] obj_arr) { }\n\n    void test1() {\n        Object[] arr1 =  { t -> { } };\n        Object[][] arr2 =  { { t -> { } } };\n    }\n\n    void test2() {\n        Object[] arr1 =  new Object[]{ t -> { } };\n        Object[][] arr2 =  new Object[][]{ { t -> { } } };\n    }\n\n    void test3() {\n        apply(new Object[]{ t -> { } });\n        apply(new Object[][]{ { t -> { } } });\n    }\n\n    void test4() {\n        Block<?>[] arr1 =  { t -> t };\n        Block<?>[] arr2 =  new Block<?>[]{ t -> t };\n        apply(new Block<?>[]{ t -> { }, t -> { } });\n    }\n}\n");
        checkCompile(true, "LambdaExpr10.out", "-XDrawDiagnostics", "LambdaExpr10.java");
    }
}
