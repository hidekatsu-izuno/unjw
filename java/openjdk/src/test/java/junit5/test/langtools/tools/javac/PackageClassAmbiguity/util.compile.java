// OpenJDK 25 compiler fixture: test/langtools/tools/javac/PackageClassAmbiguity/util.java
class Compile9b3eef86bd17Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/PackageClassAmbiguity");
        fixture("util.out",
                "util.java:13:17: compiler.err.cant.resolve.location: kindname.class, Set, , , (compiler.misc.location: kindname.class, java.util, null)\nutil.java:16:5: compiler.err.cant.resolve.location: kindname.class, Set, , , (compiler.misc.location: kindname.class, java.util, null)\n2 errors\n");
        fixture("util.java",
                "\n\n\n\n\n\n\n\n\n\n\npackage java;\nimport java.util.Set;\n\nclass util {\n    Set x;\n}\n");
        checkCompile(true, "util.out", "-XDrawDiagnostics", "util.java");
    }
}
