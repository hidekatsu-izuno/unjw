// OpenJDK 25 compiler fixture: test/langtools/tools/javac/rawDiags/Error.java
class Compile8238d475ddd1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/rawDiags");
        fixture("Error.out",
                "Error.java:10:1: compiler.err.premature.eof\n1 error\n");
        fixture("Error.java",
                "\n\n\n\n\n\nclass Error\n{\n    static void error\n");
        checkCompile(true, "Error.out", "-XDrawDiagnostics", "Error.java");
    }
}
