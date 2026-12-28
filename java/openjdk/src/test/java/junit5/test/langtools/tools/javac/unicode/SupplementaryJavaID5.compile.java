// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/SupplementaryJavaID5.java
class Compiled30be99000b7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("SupplementaryJavaID5.out",
                "SupplementaryJavaID5.java:14:12: compiler.err.illegal.char: \\ud834\\udd00\n1 error\n");
        fixture("SupplementaryJavaID5.java",
                "\n\n\n\n\n\n\n\n\n\n\npublic class SupplementaryJavaID5 {\n    // U+1D100 (\\ud834\\udd00): MUSICAL SYMBOL SINGLE BARLINE (can be none of start nor part)\n    int abc\\ud834\\udd00;\n}\n");
        checkCompile(true, "SupplementaryJavaID5.out", "-XDrawDiagnostics", "SupplementaryJavaID5.java");
    }
}
