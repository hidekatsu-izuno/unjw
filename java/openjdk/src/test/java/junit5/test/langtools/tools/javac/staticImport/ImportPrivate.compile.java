// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/ImportPrivate.java
class Compile069e1b6789d8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport");
        fixture("ImportPrivate.out",
                "ImportPrivate.java:12:1: compiler.err.cant.resolve.location: kindname.static, m, null, null, (compiler.misc.location: kindname.class, importPrivate.A, null)\nImportPrivate.java:22:9: compiler.err.cant.resolve.location.args: kindname.method, m, , , (compiler.misc.location: kindname.class, importPrivate.MyTest, null)\n2 errors\n");
        fixture("ImportPrivate.java",
                "\n\n\n\n\n\n\n\n\npackage importPrivate;\n\nimport static importPrivate.A.m;\n\nclass A {\n    private static int m() {\n        return 8;\n    }\n}\n\nclass MyTest {\n    public static void meth() {\n        m();\n    }\n}\n");
        checkCompile(true, "ImportPrivate.out", "-XDrawDiagnostics", "ImportPrivate.java");
    }
}
