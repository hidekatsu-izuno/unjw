// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference71.java
class Compiledafa1a6821bbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference71.out",
                "MethodReference71.java:24:10: compiler.err.ref.ambiguous: g, kindname.method, <Z>g(MethodReference71.F<Z>), MethodReference71, kindname.method, <Z>g(MethodReference71.G<Z>), MethodReference71\nMethodReference71.java:24:11: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: Z, (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, m2, java.lang.Integer[], java.lang.Object, kindname.class, MethodReference71, (compiler.misc.varargs.argument.mismatch: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.Integer)))))\n2 errors\n");
        fixture("MethodReference71.java",
                "\n\n\n\n\n\nclass MethodReference71 {\n    interface F<X> {\n        void m(X x);\n    }\n\n    interface G<X> {\n        Integer m(X x);\n    }\n\n    void m1(Integer i) { }\n    void m2(Integer... i) { }\n\n    <Z> void g(F<Z> f) { }\n    <Z> void g(G<Z> g) { }\n\n    void test() {\n         g(this::m1); //ok\n         g(this::m2); //ambiguous (stuck!)\n    }\n}\n");
        checkCompile(true, "MethodReference71.out", "-XDrawDiagnostics", "MethodReference71.java");
    }
}
