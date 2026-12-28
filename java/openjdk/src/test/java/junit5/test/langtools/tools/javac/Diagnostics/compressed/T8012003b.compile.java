// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/compressed/T8012003b.java
class Compilebd17e247cc33Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/compressed");
        fixture("T8012003b.out",
                "T8012003b.java:30:12: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, g, java.lang.String, compiler.misc.no.args, kindname.class, T8012003b, (compiler.misc.arg.length.mismatch)))\nT8012003b.java:31:16: compiler.err.prob.found.req: (compiler.misc.stat.expr.expected)\nT8012003b.java:32:22: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.conditional.target.cant.be.void))\nT8012003b.java:33:12: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Integer, java.lang.String)))\nT8012003b.java:34:12: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\nT8012003b.java:35:12: compiler.err.invalid.mref: kindname.method, (compiler.misc.cant.resolve.location.args: kindname.method, k, , java.lang.String, (compiler.misc.location: kindname.class, T8012003b, null))\n- compiler.note.compressed.diags\n6 errors\n");
        fixture("T8012003b.java",
                "\n\n\n\n\n\n\n\nclass T8012003b {\n\n    interface Consumer_V<X> {\n        void m(X x);\n    }\n\n    interface Consumer_NV<X> {\n        Integer m(X x);\n    }\n\n    void m1(Runnable r) { }\n    void m1(Runnable r, String s) { }\n\n    void m2(Consumer_V<Integer> ci) { }\n\n    void m3(Consumer_NV<String> ci) { }\n\n    void g(String arg) { }\n    String g2(String arg) { return arg; }\n\n    void test() {\n        m1(this::g);\n        m1(()->1);\n        m1(()->false ? \"\" : \"\");\n        m2(this::g);\n        m3(this::g2);\n        m3(this::k);\n    }\n}\n");
        checkCompile(true, "T8012003b.out", "-XDrawDiagnostics", "-Xdiags:compact", "T8012003b.java");
    }
}
