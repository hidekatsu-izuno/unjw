// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver01.java
class Compileb2ab7e254415Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver01.out",
                "FailOver01.java:10:22: compiler.err.expected: ';'\nFailOver01.java:10:16: compiler.err.cant.resolve.location: kindname.variable, x, , , (compiler.misc.location: kindname.class, Test, null)\n2 errors\n");
        fixture("FailOver01.java",
                "\n\n\n\n\n\n\n\n\nclass Test { { x = \"\" } }\n");
        checkCompile(true, "FailOver01.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver01.java");
    }
}
