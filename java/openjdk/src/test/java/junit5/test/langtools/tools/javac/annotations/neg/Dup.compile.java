// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Dup.java
class Compile110d8743283dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Dup.out",
                "Dup.java:11:1: compiler.err.duplicate.annotation.missing.container: Dup\n1 error\n");
        fixture("Dup.java",
                "\n\n\n\n\n\n\n\n\n@Dup\n@Dup\n@interface Dup {}\n");
        checkCompile(true, "Dup.out", "-XDrawDiagnostics", "Dup.java");
    }
}
