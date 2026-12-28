// OpenJDK 25 compiler fixture: test/langtools/tools/javac/diags/DiagnosticRewriterTest.java
class Compile7a387ead3076Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/diags");
        fixture("DiagnosticRewriterTest.out",
                "DiagnosticRewriterTest.java:12:15: compiler.err.prob.found.req: (compiler.misc.possible.loss.of.precision: long, int)\n- compiler.note.compressed.diags\n1 error\n");
        fixture("DiagnosticRewriterTest.java",
                "\n\n\n\n\n\n\nclass DiagnosticRewriterTest {\n   void test() {\n      new Object() {\n         void g() {\n            m(2L);\n         }\n      };\n   }\n\n   void m(int i) { }\n}\n");
        checkCompile(true, "DiagnosticRewriterTest.out", "-Xdiags:compact", "-XDrawDiagnostics", "DiagnosticRewriterTest.java");
    }
}
