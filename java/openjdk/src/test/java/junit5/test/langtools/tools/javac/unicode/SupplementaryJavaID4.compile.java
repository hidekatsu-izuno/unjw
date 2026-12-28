// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/SupplementaryJavaID4.java
class Compile888d189a2a3bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("SupplementaryJavaID4.out",
                "SupplementaryJavaID4.java:14:9: compiler.err.illegal.char: \\ud834\\udd7b\n1 error\n");
        fixture("SupplementaryJavaID4.java",
                "\n\n\n\n\n\n\n\n\n\n\npublic class SupplementaryJavaID4 {\n    // U+1D17B (\\ud834\\udd7b): MUSICAL SYMBOL COMBINING ACCENT (can only be part)\n    int \\ud834\\udd7b;\n}\n");
        checkCompile(true, "SupplementaryJavaID4.out", "-XDrawDiagnostics", "SupplementaryJavaID4.java");
    }
}
