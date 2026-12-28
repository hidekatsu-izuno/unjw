// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/Superarg2.java
class Compiled94bc376381fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("Superarg2.out",
                "Superarg2.java:25:14: compiler.err.cant.apply.symbols: kindname.constructor, U, java.lang.String,{(compiler.misc.inapplicable.method: kindname.constructor, T.U, <B>T.U(B), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))),(compiler.misc.inapplicable.method: kindname.constructor, T.U, T.U(int), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, int)))}\n1 error\n");
        fixture("Superarg2.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for inner super constructor\n\nclass T<X> {\n\n    class U<Y> extends T<X> {\n        <B> U(B b) {\n            <Object>super();\n        }\n        U(int i) {\n            <Object>this(\"\");\n        }\n    }\n\n    class V<Z> extends U<Z> {\n        <C> V(T<X> t) {\n            t.<Integer>super(\"\");\n        }\n    }\n\n    <A> T() {\n    }\n\n    <K> void f() {\n        this.<Object>f();\n    }\n}\n");
        checkCompile(true, "Superarg2.out", "-XDrawDiagnostics", "Superarg2.java");
    }
}
