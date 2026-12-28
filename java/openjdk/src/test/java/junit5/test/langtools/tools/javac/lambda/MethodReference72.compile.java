// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference72.java
class Compilea0ffbb0d3d50Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference72.out",
                "MethodReference72.java:18:9: compiler.err.cant.apply.symbol: kindname.method, g, MethodReference72.F<Z>, @11, kindname.class, MethodReference72, (compiler.misc.infer.no.conforming.assignment.exists: Z, (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, m1, java.lang.Integer, Z[], kindname.class, MethodReference72, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: Z[], java.lang.Integer)))))\n1 error\n");
        fixture("MethodReference72.java",
                "\n\n\n\n\n\nclass MethodReference72 {\n    interface F<X> {\n        @SuppressWarnings(\"unchecked\")\n        void m(X... x);\n    }\n\n    void m1(Integer i) { }\n\n    <Z> void g(F<Z> f) { }\n\n    void test() {\n        g(this::m1); //bad method reference argument type\n    }\n}\n");
        checkCompile(true, "MethodReference72.out", "-XDrawDiagnostics", "MethodReference72.java");
    }
}
