// OpenJDK 25 compiler fixture: test/langtools/tools/javac/sourcePath2/SourcePath2.java
class Compileedae343b5728Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/sourcePath2");
        fixture("SourcePath2.out",
                "SourcePath2A.java:9:5: compiler.err.cant.resolve.location: kindname.class, this_should_not, , , (compiler.misc.location: kindname.class, p.Trash, null)\n1 error\n");
        fixture("SourcePath2.java",
                "\n\n\n\n\n\n\n\n\nimport p.SourcePath2A;\n\npublic class SourcePath2 {}\n");
        fixture("p/SourcePath2A.java", "/* /nodynamiccopyright/ */\n\npackage p;\n\npublic class SourcePath2A {\n}\n\nclass Trash {\n    this_should_not compile_at_all;\n}\n");
        checkCompile(true, "SourcePath2.out", "-XDrawDiagnostics", "SourcePath2.java");
    }
}
