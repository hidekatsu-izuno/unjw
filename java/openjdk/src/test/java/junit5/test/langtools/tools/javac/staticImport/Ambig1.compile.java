// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/Ambig1.java
class Compile5270d15f328dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport");
        fixture("Ambig1.out",
                "Ambig1.java:24:9: compiler.err.ref.ambiguous: f, kindname.method, f(int), ambig1.B, kindname.method, f(int), ambig1.A\n1 error\n");
        fixture("Ambig1.java",
                "\n\n\n\n\n\n\n\n\npackage ambig1;\n\nimport static ambig1.A.f;\nimport static ambig1.B.f;\n\nclass A {\n    static void f(int i) {}\n}\nclass B {\n    static void f(int i) {}\n}\n\nclass Main {\n    void g() {\n        f(2);\n    }\n}\n");
        checkCompile(true, "Ambig1.out", "-XDrawDiagnostics", "Ambig1.java");
    }
}
