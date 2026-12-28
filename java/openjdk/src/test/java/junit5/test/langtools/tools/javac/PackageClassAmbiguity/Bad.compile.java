// OpenJDK 25 compiler fixture: test/langtools/tools/javac/PackageClassAmbiguity/Bad.java
class Compileb2a9186ab148Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/PackageClassAmbiguity");
        fixture("Bad.out",
                "Bad.java:12:1: compiler.err.pkg.clashes.with.class.of.same.name: java.lang.String\n1 error\n");
        fixture("Bad.java",
                "\n\n\n\n\n\n\n\n\n\n\npackage java.lang.String;\n\nclass Bad {\n}\n");
        checkCompile(true, "Bad.out", "-XDrawDiagnostics", "Bad.java");
    }
}
