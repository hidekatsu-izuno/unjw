// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/compressed/T8012003c.java
class Compile63861a264bceTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/compressed");
        fixture("T8012003c.out",
                "T8012003c.java:18:15: compiler.err.report.access: m(), private, P\n1 error\n");
        fixture("T8012003c.java",
                "\n\n\n\n\n\n\n\nclass T8012003c {\n\n    interface I {\n        void m(P p);\n    }\n\n    void m(I i) { }\n\n    void test() {\n        m(p->p.m());\n    }\n}\n\nclass P {\n    private void m() { }\n}\n");
        checkCompile(true, "T8012003c.out", "-XDrawDiagnostics", "-Xdiags:compact", "T8012003c.java");
    }
}
