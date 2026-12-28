// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/compressed/T8020286.java
class Compileb59825a0cfb2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/compressed");
        fixture("T8020286.out",
                "T8020286.java:12:13: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.String)\nT8020286.java:13:10: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.String)\n- compiler.note.compressed.diags\n2 errors\n");
        fixture("T8020286.java",
                "\n\n\n\n\n\n\nclass T8020286 {\n   void m(String s) { }\n   void m(Integer i, String s) { }\n   void test() {\n       m(1, 1);\n       m(1);\n   }\n}\n");
        checkCompile(true, "T8020286.out", "-XDrawDiagnostics", "-Xdiags:compact", "T8020286.java");
    }
}
