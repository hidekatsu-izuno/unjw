// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv10.java
class Compilee0cb151888b7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv10.out",
                "LambdaConv10.java:15:39: compiler.err.prob.found.req: (compiler.misc.incompatible.arg.types.in.lambda)\n1 error\n");
        fixture("LambdaConv10.java",
                "\n\n\n\n\n\n\n\n\nclass LambdaConv10 {\n\n    interface Method1<R, A1> { public R call( A1 a1 ); }\n\n    public static void meth() {\n        Method1<Integer,Integer> m1 = (int i) -> 2 * i;\n    }\n}\n");
        checkCompile(true, "LambdaConv10.out", "-XDrawDiagnostics", "LambdaConv10.java");
    }
}
