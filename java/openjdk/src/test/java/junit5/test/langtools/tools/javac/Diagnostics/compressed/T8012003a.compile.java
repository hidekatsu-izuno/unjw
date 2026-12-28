// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/compressed/T8012003a.java
class Compile13da3b270436Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/compressed");
        fixture("T8012003a.out",
                "T8012003a.java:19:12: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer)\nT8012003a.java:20:20: compiler.err.prob.found.req: (compiler.misc.incompatible.type.in.conditional: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer))\nT8012003a.java:21:12: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer)\nT8012003a.java:22:9: compiler.err.cant.apply.symbols: kindname.method, m3, char,{(compiler.misc.inapplicable.method: kindname.method, T8012003a, m3(java.lang.Integer), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: char, java.lang.Integer))),(compiler.misc.inapplicable.method: kindname.method, T8012003a, m3(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: char, java.lang.String)))}\n- compiler.note.compressed.diags\n4 errors\n");
        fixture("T8012003a.java",
                "\n\n\n\n\n\n\n\nclass T8012003a {\n    void m1(Integer i) { }\n\n    void m2(Integer i) { }\n    void m2(Integer i, Object o) { }\n\n    void m3(Integer i) { }\n    void m3(String s) { }\n\n    void test() {\n        m1(\"\");\n        m1(false ? \"\" : \"\");\n        m2(\"\");\n        m3('x');\n    }\n}\n");
        checkCompile(true, "T8012003a.out", "-XDrawDiagnostics", "-Xdiags:compact", "T8012003a.java");
    }
}
