// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/PrivateStaticImport.java
class Compile0e63c967462eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport");
        fixture("PrivateStaticImport.out",
                "PrivateStaticImport.java:18:17: compiler.err.cant.resolve.location: kindname.variable, FOO_VALUE, , , (compiler.misc.location: kindname.class, psi.Bar, null)\n1 error\n");
        fixture("PrivateStaticImport.java",
                "\n\n\n\n\n\n\n\n\npackage psi;\n\nimport static psi.Foo.*;\n\nclass Foo {\n    private static int FOO_VALUE = 55;\n}\nclass Bar {\n    int value = FOO_VALUE;\n}\n");
        checkCompile(true, "PrivateStaticImport.out", "-XDrawDiagnostics", "PrivateStaticImport.java");
    }
}
