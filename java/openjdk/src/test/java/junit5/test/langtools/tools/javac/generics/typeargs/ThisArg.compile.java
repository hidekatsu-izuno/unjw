// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/ThisArg.java
class Compile9f2f97e2f7b9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("ThisArg.out",
                "ThisArg.java:19:13: compiler.err.cant.apply.symbols: kindname.constructor, U, java.lang.String,{(compiler.misc.inapplicable.method: kindname.constructor, T.U, <B>T.U(B), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))),(compiler.misc.inapplicable.method: kindname.constructor, T.U, T.U(int), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, int)))}\n1 error\n");
        fixture("ThisArg.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for this constructor\n\nclass T<X> {\n\n    class U<Y> extends T<X> {\n        <B> U(B b) {\n            <Object>super();\n        }\n        U(int i) {\n            <Integer>this(\"\");\n        }\n    }\n\n    class V<Z> extends U<Z> {\n        <C> V(T<X> t) {\n            t.<Object>super(\"\");\n        }\n    }\n\n    <A> T() {\n    }\n\n    <K> void f() {\n        this.<Object>f();\n    }\n}\n");
        checkCompile(true, "ThisArg.out", "-XDrawDiagnostics", "ThisArg.java");
    }
}
