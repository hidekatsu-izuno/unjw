// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/Shadow.java
class Compileaa6eb4d228d8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport");
        fixture("Shadow.out",
                "Shadow.java:25:9: compiler.err.cant.apply.symbol: kindname.method, m1, int, compiler.misc.no.args, kindname.class, shadow.T2, (compiler.misc.arg.length.mismatch)\n1 error\n");
        fixture("Shadow.java",
                "\n\n\n\n\n\n\n\n\npackage shadow;\n\nimport static shadow.T1.*;\nimport static shadow.T2.m1;\n\nclass T1 {\n    public static void m1() {}\n}\n\nclass T2 {\n    public static void m1(int i) {}\n}\n\nclass Test {\n    void foo() {\n        m1(); // <-- is this an error?\n    }\n}\n");
        checkCompile(true, "Shadow.out", "-XDrawDiagnostics", "Shadow.java");
    }
}
