// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/BoxedArray.java
class Compilecc6bd0d4c117Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast");
        fixture("BoxedArray.out",
                "BoxedArray.java:13:22: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Integer[], int[])\n1 error\n");
        fixture("BoxedArray.java",
                "\n\n\n\n\n\n\n\n\npublic class BoxedArray {\n    int[] a2;\n    void f(Integer[] a1) {\n        a2 = (int[]) a1;\n    }\n}\n");
        checkCompile(true, "BoxedArray.out", "-XDrawDiagnostics", "BoxedArray.java");
    }
}
