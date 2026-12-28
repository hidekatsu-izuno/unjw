// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/StaticImport2.java
class Compile65de9b7feff3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport");
        fixture("StaticImport2.out",
                "StaticImport2.java:24:17: compiler.err.ref.ambiguous: K, kindname.variable, K, p.B, kindname.variable, K, p.A\n1 error\n");
        fixture("StaticImport2.java",
                "\n\n\n\n\n\n\n\n\npackage p;\n\nimport static p.A.*;\nimport static p.B.*;\n\ninterface A {\n    int K = 3;\n}\ninterface B {\n    int K = 4;\n}\n\nclass C {\n    void f() {\n        int x = K; // ambiguous\n    }\n}\n");
        checkCompile(true, "StaticImport2.out", "-XDrawDiagnostics", "StaticImport2.java");
    }
}
