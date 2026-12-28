// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typeargs/Metharg2.java
class Compile757e4cdf0ea3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typeargs");
        fixture("Metharg2.out",
                "Metharg2.java:39:10: compiler.err.cant.apply.symbol: kindname.method, f, K, java.lang.String, kindname.class, T<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\n1 error\n");
        fixture("Metharg2.java",
                "\n\n\n\n\n\n\n\n\n// Test type mismatch on type argument for qualified method call\n\nclass T<X> {\n\n    class U<Y> extends T<X> {\n        <B> U() {\n            <Object>super();\n        }\n        U(int i) {\n            <Object>this();\n        }\n    }\n\n    class V<Z> extends U<Z> {\n        <C> V(T<X> t) {\n            t.<Object>super();\n        }\n    }\n\n    <A> T() {\n    }\n\n    <K> void f(K k) {\n        this.<Object>f(\"\");\n    }\n\n    public static void meth() {\n        T<Integer> x = new <Object>T<Integer>();\n        T<Integer>.U<Float> y = x.new <Object>U<Float>();\n        x.<Integer>f(\"\");\n    }\n}\n");
        checkCompile(true, "Metharg2.out", "-XDrawDiagnostics", "Metharg2.java");
    }
}
