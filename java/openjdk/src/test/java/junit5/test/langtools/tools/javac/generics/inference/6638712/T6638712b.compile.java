// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6638712/T6638712b.java
class Compilecd1f9497f065Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6638712");
        fixture("T6638712b.out",
                "T6638712b.java:14:21: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: T, (compiler.misc.eq.bounds: java.lang.Integer), (compiler.misc.upper.bounds: java.lang.String,java.lang.Object))\n1 error\n");
        fixture("T6638712b.java",
                "\n\n\n\n\n\n\n\nclass T6638712b<X> {\n\n    <I extends T6638712b<T>, T> T m(I test) { return null; }\n\n    void test(T6638712b<Integer> x) {\n        String i = m(x);\n    }\n}\n");
        checkCompile(true, "T6638712b.out", "-XDrawDiagnostics", "T6638712b.java");
    }
}
