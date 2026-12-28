// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/4941882/T4941882.java
class Compile9fe7155e7106Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/4941882");
        fixture("T4941882.out",
                "T4941882.java:13:17: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: java.lang.Object[],java.lang.Object), (compiler.misc.lower.bounds: float[],int[]))\n1 error\n");
        fixture("T4941882.java",
                "\n\n\n\n\n\n\npublic class T4941882 {\n    static <T> T f(T a, T b) {\n        return a;\n    }\n    static Object[] main(int[] a, float[] b) {\n        return f(a, b);\n    }\n}\n");
        checkCompile(true, "T4941882.out", "-XDrawDiagnostics", "T4941882.java");
    }
}
