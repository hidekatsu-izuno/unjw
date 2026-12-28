// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8152411/T8152411.java
class Compilee8a4a33307fbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8152411");
        fixture("T8152411.out",
                "T8152411.java:16:29: compiler.err.prob.found.req: (compiler.misc.incompatible.upper.bounds: A2, java.lang.String,B,java.lang.Object,java.lang.Integer,A)\n1 error\n");
        fixture("T8152411.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T8152411 {\n        <A2 extends A, A> A m(List<? super A2> a2) { return null; }\n        <B> B g(B b) { return null; }\n\n        void test() {\n                List<Integer> I = null;\n                String s = g(m(I));\n        }\n}\n");
        checkCompile(true, "T8152411.out", "-XDrawDiagnostics", "T8152411.java");
    }
}
