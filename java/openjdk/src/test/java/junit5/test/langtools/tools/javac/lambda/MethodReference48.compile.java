// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference48.java
class Compile05bc7b44999cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference48.out",
                "MethodReference48.java:38:11: compiler.err.cant.apply.symbol: kindname.method, g1, MethodReference48.SAM1, @12, kindname.class, MethodReference48, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: java.lang.String, MethodReference48.Foo<java.lang.Object>)))\nMethodReference48.java:41:9: compiler.err.ref.ambiguous: g4, kindname.method, g4(MethodReference48.SAM2), MethodReference48, kindname.method, g4(MethodReference48.SAM3), MethodReference48\n2 errors\n");
        fixture("MethodReference48.java",
                "\n\n\n\n\n\n\n\npublic class MethodReference48 {\n\n    static class Foo<X> {\n        X m() { return null; };\n    }\n\n    interface SAM1 {\n        Foo<Object> m(Foo<String> fs);\n    }\n\n    interface SAM2 {\n        Integer m(Foo<Integer> fi);\n    }\n\n    interface SAM3 {\n        Object m(Foo<Integer> fi);\n    }\n\n    static void g1(SAM1 s) { } //return type not compatible\n\n    static void g2(SAM2 s) { } //ok\n\n    static void g3(SAM3 s) { } //ok\n\n    static void g4(SAM1 s) { } //return type not compatible\n    static void g4(SAM2 s) { } //ok\n    static void g4(SAM3 s) { } //ok\n\n    public static void meth() {\n        g1(Foo::m);\n        g2(Foo::m);\n        g3(Foo::m);\n        g4(Foo::m);\n    }\n}\n");
        checkCompile(true, "MethodReference48.out", "-XDrawDiagnostics", "MethodReference48.java");
    }
}
