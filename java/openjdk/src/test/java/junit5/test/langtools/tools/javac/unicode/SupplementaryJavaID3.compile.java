// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/SupplementaryJavaID3.java
class Compile08ff7224c449Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("SupplementaryJavaID3.out",
                "SupplementaryJavaID3.java:12:12: compiler.err.illegal.char: \\ud801\nSupplementaryJavaID3.java:12:18: compiler.err.illegal.char: \\ud801\n2 errors\n");
        fixture("SupplementaryJavaID3.java",
                "\n\n\n\n\n\n\n\n\n\npublic class SupplementaryJavaID3 {\n    int abc\\ud801\\ud801;\n}\n");
        checkCompile(true, "SupplementaryJavaID3.out", "-XDrawDiagnostics", "SupplementaryJavaID3.java");
    }
}
