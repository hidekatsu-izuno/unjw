// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference44.java
class Compile696fbf78a96dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference44.out",
                "MethodReference44.java:40:11: compiler.err.cant.apply.symbol: kindname.method, g1, MethodReference44.SAM1, @12, kindname.class, MethodReference44, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.upper.bounds: java.lang.Number))))\nMethodReference44.java:42:11: compiler.err.cant.apply.symbol: kindname.method, g3, MethodReference44.SAM3, @12, kindname.class, MethodReference44, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.Object), (compiler.misc.upper.bounds: java.lang.Number))))\nMethodReference44.java:43:9: compiler.err.ref.ambiguous: g4, kindname.method, g4(MethodReference44.SAM2), MethodReference44, kindname.method, g4(MethodReference44.SAM3), MethodReference44\n3 errors\n");
        fixture("MethodReference44.java",
                "\n\n\n\n\n\n\n\npublic class MethodReference44 {\n\n    static class SuperFoo<X> { }\n\n    static class Foo<X extends Number> extends SuperFoo<X> { }\n\n    interface SAM1 {\n        SuperFoo<String> m();\n    }\n\n    interface SAM2 {\n        SuperFoo<Integer> m();\n    }\n\n    interface SAM3 {\n        SuperFoo<Object> m();\n    }\n\n    static <X extends Number> Foo<X> m() { return null; }\n\n    static void g1(SAM1 s) { }\n\n    static void g2(SAM2 s) { }\n\n    static void g3(SAM3 s) { }\n\n    static void g4(SAM1 s) { }\n    static void g4(SAM2 s) { }\n    static void g4(SAM3 s) { }\n\n    public static void meth() {\n        g1(MethodReference44::m);\n        g2(MethodReference44::m);\n        g3(MethodReference44::m);\n        g4(MethodReference44::m);\n    }\n}\n");
        checkCompile(true, "MethodReference44.out", "-XDrawDiagnostics", "MethodReference44.java");
    }
}
