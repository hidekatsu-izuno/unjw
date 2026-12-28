// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6838943/T6838943.java
class Compile96bd86cacf8bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6838943");
        fixture("T6838943.out",
                "T6838943.java:13:14: compiler.err.cant.apply.symbol: kindname.method, m, T6838943.A<Z>,Z, T6838943.A<T6838943.B>,T6838943.B, kindname.class, T6838943.C<X>, (compiler.misc.infer.no.conforming.assignment.exists: Z, (compiler.misc.inconvertible.types: T6838943.A<T6838943.B>, T6838943.A<Z>))\n1 error\n");
        fixture("T6838943.java",
                "\n\n\n\n\n\nclass T6838943 {\n    static class A<X> {}\n    static class B {}\n    static class C<X> {\n        <Z> void m(X x, Z z) {\n            C<A<Z>> c = new C<A<Z>>();\n            c.m(new A<B>(), new B()); //should fail\n        }\n    }\n}\n");
        checkCompile(true, "T6838943.out", "-XDrawDiagnostics", "T6838943.java");
    }
}
