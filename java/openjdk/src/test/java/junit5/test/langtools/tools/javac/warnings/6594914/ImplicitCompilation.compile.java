// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/6594914/ImplicitCompilation.java
class Compile86b4e66c3eb5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/6594914");
        fixture("ImplicitCompilation.out",
                "Auxiliary.java:3:15: compiler.warn.has.been.deprecated: java.io.StringBufferInputStream, java.io\n1 warning\n");
        fixture("ImplicitCompilation.java",
                "\n\n\n\n\n\n\n\n\n\npublic class ImplicitCompilation {\n    private Auxiliary a;\n}\n");
        fixture("ExplicitCompilation.out",
                "Auxiliary.java:3:15: compiler.warn.has.been.deprecated: java.io.StringBufferInputStream, java.io\n1 warning\n");
        fixture("Auxiliary.java",
                "/* /nodynamiccopyright/ */\n\nimport java.io.StringBufferInputStream;\n\npublic class Auxiliary {\n\n}\n");
        useJavacProcess();
        checkCompile(false, "ImplicitCompilation.out", "--release", "8", "-XDrawDiagnostics", "-Xlint:deprecation,-options", "-sourcepath", ".", "ImplicitCompilation.java");
        checkCompile(false, "ExplicitCompilation.out", "--release", "8", "-XDrawDiagnostics", "-Xlint:deprecation,-options", "ImplicitCompilation.java", "Auxiliary.java");
    }
}
