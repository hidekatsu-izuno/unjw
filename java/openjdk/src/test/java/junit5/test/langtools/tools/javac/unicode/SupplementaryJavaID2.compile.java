// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/SupplementaryJavaID2.java
class Compilec041ecc9046fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("SupplementaryJavaID2.out",
                "SupplementaryJavaID2.java:12:9: compiler.err.illegal.char: \\ud801\nSupplementaryJavaID2.java:12:15: compiler.err.illegal.char: \\ud801\nSupplementaryJavaID2.java:12:24: compiler.err.expected: token.identifier\n3 errors\n");
        fixture("SupplementaryJavaID2.java",
                "\n\n\n\n\n\n\n\n\n\npublic class SupplementaryJavaID2 {\n    int \\ud801\\ud801abc;\n}\n");
        checkCompile(true, "SupplementaryJavaID2.out", "-XDrawDiagnostics", "SupplementaryJavaID2.java");
    }
}
