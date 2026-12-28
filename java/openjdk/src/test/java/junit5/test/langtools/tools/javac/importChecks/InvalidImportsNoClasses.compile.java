// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importChecks/InvalidImportsNoClasses.java
class Compile7a773fc2f589Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importChecks");
        fixture("InvalidImportsNoClasses.out",
                "InvalidImportsNoClasses.java:10:24: compiler.err.doesnt.exist: nonexistent.pack\n1 error\n");
        fixture("InvalidImportsNoClasses.java",
                "\n\n\n\n\n\n\n\n\nimport nonexistent.pack.cls;\n");
        checkCompile(true, "InvalidImportsNoClasses.out", "-XDrawDiagnostics", "InvalidImportsNoClasses.java");
    }
}
