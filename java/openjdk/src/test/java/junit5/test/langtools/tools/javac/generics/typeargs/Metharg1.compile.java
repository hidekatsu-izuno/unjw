// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/Metharg1.java
class Compile35c1749913ccTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("Metharg1.out",
                "Metharg1.java:33:13: compiler.err.cant.apply.symbol: kindname.method, f, K, java.lang.String, kindname.class, T<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\n1 error\n");
        fixture("Metharg1.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for method call\n\nclass T<X> {\n\n    class U<Y> extends T<X> {\n        <B> U() {\n            <Object>super();\n        }\n        U(int i) {\n            <Object>this();\n        }\n    }\n\n    class V<Z> extends U<Z> {\n        <C> V(T<X> t) {\n            t.<Object>super();\n        }\n    }\n\n    <A> T() {\n    }\n\n    <K> void f(K k) {\n        this.<Integer>f(\"\");\n    }\n}\n");
        checkCompile(true, "Metharg1.out", "-XDrawDiagnostics", "Metharg1.java");
    }
}
