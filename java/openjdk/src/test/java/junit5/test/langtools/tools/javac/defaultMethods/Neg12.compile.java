// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg12.java
class Compiled1f96d4b807eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg12.out",
                "Neg12.java:21:12: compiler.err.does.not.override.abstract: Neg12.D, m(java.lang.String), Neg12.I2\nNeg12.java:24:10: compiler.err.cant.apply.symbols: kindname.method, m, compiler.misc.no.args,{(compiler.misc.inapplicable.method: kindname.method, Neg12.I1, m(java.lang.String), (compiler.misc.arg.length.mismatch)),(compiler.misc.inapplicable.method: kindname.method, Neg12.B, m(java.lang.Integer), (compiler.misc.arg.length.mismatch))}\nNeg12.java:25:10: compiler.err.cant.apply.symbol: kindname.method, m, java.lang.Integer, compiler.misc.no.args, kindname.class, Neg12.B, (compiler.misc.arg.length.mismatch)\n3 errors\n");
        fixture("Neg12.java",
                "\n\n\n\n\nclass Neg12 {\n\n    interface I1 {\n        default void m(String s) {};\n    }\n\n    interface I2 {\n        void m(String s);\n    }\n\n    static class B {\n        void m(Integer i) { }\n    }\n\n    static class C extends B implements I1 { }\n    static class D extends B implements I2 { }\n\n    void test(C c, D d) {\n        c.m();\n        d.m();\n    }\n}\n");
        checkCompile(true, "Neg12.out", "-XDrawDiagnostics", "Neg12.java");
    }
}
