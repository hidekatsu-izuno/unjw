// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference68.java
class Compile8d8dd2621967Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference68.out",
                "MethodReference68.java:21:10: compiler.err.cant.apply.symbol: kindname.method, g, MethodReference68.F<Z>,Z[], @12,int, kindname.class, MethodReference68, (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: MethodReference68.Foo,java.lang.Object), (compiler.misc.lower.bounds: java.lang.Integer))\n1 error\n");
        fixture("MethodReference68.java",
                "\n\n\n\n\n\nclass MethodReference68 {\n    interface F<X> {\n       String m(X x);\n    }\n\n    static class Foo {\n        String getName() { return \"\"; }\n    }\n\n    @SuppressWarnings(\"unchecked\")\n    <Z> void g(F<Z> fz, Z... zs) { }\n\n    void test() {\n         g(Foo::getName);\n         g(Foo::getName, 1); //incompatible constraints, Z <: Foo, Z :> Integer\n    }\n}\n");
        checkCompile(true, "MethodReference68.out", "-XDrawDiagnostics", "MethodReference68.java");
    }
}
