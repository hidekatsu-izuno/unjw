// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importscope/ImportInaccessible.java
class Compile833fb63f4a7fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importscope");
        fixture("ImportInaccessible.out",
                "ImportInaccessible.java:11:35: compiler.err.cant.resolve.location: kindname.class, Inner, , , (compiler.misc.location: kindname.class, p.ImportInaccessible, null)\n1 error\n");
        fixture("ImportInaccessible.java",
                "\n\n\n\n\n\npackage p;\nimport p.ImportInaccessible.Nested.*;\n\nclass ImportInaccessible {\n    static class Nested<X extends Inner> {\n        private static class Inner{}\n     }\n}\n");
        checkCompile(true, "ImportInaccessible.out", "-XDrawDiagnostics", "ImportInaccessible.java");
    }
}
