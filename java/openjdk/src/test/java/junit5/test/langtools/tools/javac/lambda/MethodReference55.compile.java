// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference55.java
class Compile68ddbe2e1087Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference55.out",
                "MethodReference55.java:13:11: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.bad.static.method.in.bound.lookup: kindname.method, m(java.lang.Object)))\nMethodReference55.java:16:9: compiler.err.cant.apply.symbol: kindname.method, g, MethodReference55.V, @11, kindname.class, MethodReference55<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.bad.static.method.in.bound.lookup: kindname.method, m(java.lang.Object))))\n2 errors\n");
        fixture("MethodReference55.java",
                "\n\n\n\n\n\nclass MethodReference55<X> {\n\n    interface V {\n        void m(Object o);\n    }\n\n    V v = new MethodReference55<String>()::m;\n\n    void test() {\n        g(new MethodReference55<String>()::m);\n    }\n\n    void g(V v) { }\n\n    static void m(Object o) { };\n}\n");
        checkCompile(true, "MethodReference55.out", "-XDrawDiagnostics", "MethodReference55.java");
    }
}
