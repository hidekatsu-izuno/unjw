// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference41.java
class Compile8cee1fa62366Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference41.out",
                "MethodReference41.java:38:11: compiler.err.cant.apply.symbol: kindname.method, m1, MethodReference41.SAM1, @12, kindname.class, MethodReference41, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Foo, java.lang.Number, java.lang.String, kindname.class, MethodReference41.Foo<X>, (compiler.misc.incompatible.bounds: X, (compiler.misc.upper.bounds: java.lang.Number), (compiler.misc.lower.bounds: java.lang.String)))))\nMethodReference41.java:40:11: compiler.err.cant.apply.symbol: kindname.method, m3, MethodReference41.SAM3, @12, kindname.class, MethodReference41, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Foo, java.lang.Number, java.lang.Object, kindname.class, MethodReference41.Foo<X>, (compiler.misc.incompatible.bounds: X, (compiler.misc.upper.bounds: java.lang.Number), (compiler.misc.lower.bounds: java.lang.Object)))))\nMethodReference41.java:41:9: compiler.err.ref.ambiguous: m4, kindname.method, m4(MethodReference41.SAM2), MethodReference41, kindname.method, m4(MethodReference41.SAM3), MethodReference41\n3 errors\n");
        fixture("MethodReference41.java",
                "\n\n\n\n\n\n\n\npublic class MethodReference41 {\n\n    interface SAM1 {\n       void m(String s);\n    }\n\n    interface SAM2 {\n       void m(Integer s);\n    }\n\n    interface SAM3 {\n       void m(Object o);\n    }\n\n    static class Foo<X extends Number> {\n        Foo(X x) { }\n    }\n\n    static void m1(SAM1 s) { }\n\n    static void m2(SAM2 s) { }\n\n    static void m3(SAM3 s) { }\n\n    static void m4(SAM1 s) { }\n    static void m4(SAM2 s) { }\n    static void m4(SAM3 s) { }\n\n    public static void meth() {\n        m1(Foo::new);\n        m2(Foo::new);\n        m3(Foo::new);\n        m4(Foo::new);\n    }\n}\n");
        checkCompile(true, "MethodReference41.out", "-XDrawDiagnostics", "MethodReference41.java");
    }
}
