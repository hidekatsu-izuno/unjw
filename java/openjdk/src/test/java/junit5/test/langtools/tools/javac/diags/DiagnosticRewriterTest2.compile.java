// OpenJDK 25 compiler fixture: test/langtools/tools/javac/diags/DiagnosticRewriterTest2.java
class Compileb4a5345fc736Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/diags");
        fixture("DiagnosticRewriterTest2.out",
                "DiagnosticRewriterTest2.java:15:15: compiler.err.prob.found.req: (compiler.misc.possible.loss.of.precision: long, int)\nDiagnosticRewriterTest2.java:16:13: compiler.err.cant.apply.symbol: kindname.method, m, int, compiler.misc.no.args, kindname.class, DiagnosticRewriterTest2, (compiler.misc.arg.length.mismatch)\n- compiler.note.compressed.diags\n2 errors\n");
        fixture("DiagnosticRewriterTest2.java",
                "\n\n\n\n\n\n\nclass DiagnosticRewriterTest2 {\n   class Bar {\n       Bar(Object o) { }\n   }\n   void test() {\n      new Bar(null) {\n         void g() {\n            m(2L);\n            m();\n         }\n      };\n   }\n\n   void m(int i) { }\n}\n");
        checkCompile(true, "DiagnosticRewriterTest2.out", "-Xdiags:compact", "-XDrawDiagnostics", "DiagnosticRewriterTest2.java");
    }
}
