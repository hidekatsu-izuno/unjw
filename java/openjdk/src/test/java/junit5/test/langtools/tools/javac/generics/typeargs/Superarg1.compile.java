// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/Superarg1.java
class Compile0ca92547ca8bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("Superarg1.out",
                "Superarg1.java:16:13: compiler.err.cant.apply.symbol: kindname.constructor, T, A, java.lang.String, kindname.class, T<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\n1 error\n");
        fixture("Superarg1.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for super constructor\n\nclass T<X> {\n\n    class U<Y> extends T<X> {\n        <B> U() {\n            <Integer>super(\"\");\n        }\n        U(int i) {\n            <Object>this();\n        }\n    }\n\n    class V<Z> extends U<Z> {\n        <C> V(T<X> t) {\n            t.<Object>super();\n        }\n    }\n\n    <A> T(A a) {\n    }\n\n    <K> void f() {\n        this.<Object>f();\n    }\n}\n");
        checkCompile(true, "Superarg1.out", "-XDrawDiagnostics", "Superarg1.java");
    }
}
