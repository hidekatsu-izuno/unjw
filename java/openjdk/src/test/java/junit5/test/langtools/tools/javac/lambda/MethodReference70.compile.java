// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference70.java
class Compileb1ea1730f140Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference70.out",
                "MethodReference70.java:26:10: compiler.err.ref.ambiguous: g, kindname.method, <Z>g(MethodReference70.F<Z>), MethodReference70, kindname.method, <Z>g(MethodReference70.G<Z>), MethodReference70\nMethodReference70.java:26:11: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: Z, (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbols: kindname.method, m2, java.lang.Object,{(compiler.misc.inapplicable.method: kindname.method, MethodReference70, m2(java.lang.Integer), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.Integer))),(compiler.misc.inapplicable.method: kindname.method, MethodReference70, m2(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.String)))})))\n2 errors\n");
        fixture("MethodReference70.java",
                "\n\n\n\n\n\nclass MethodReference70 {\n    interface F<X> {\n        void m(X x);\n    }\n\n    interface G<X> {\n        Integer m(X x);\n    }\n\n    void m1(Integer i) { }\n\n    void m2(Integer i) { }\n    void m2(String i) { }\n\n    <Z> void g(F<Z> fz) { }\n    <Z> void g(G<Z> gz) { }\n\n    void test() {\n         g(this::m1); //ok\n         g(this::m2); //ambiguous (stuck!)\n    }\n}\n");
        checkCompile(true, "MethodReference70.out", "-XDrawDiagnostics", "MethodReference70.java");
    }
}
