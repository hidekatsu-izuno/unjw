// OpenJDK 25 compiler fixture: test/langtools/tools/javac/records/RecordDeclarationSyntaxTest.java
class Compilef5944707c655Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/records");
        fixture("RecordDeclarationSyntaxTest.out",
                "RecordDeclarationSyntaxTest.java:9:13: compiler.err.expected: '('\nRecordDeclarationSyntaxTest.java:9:14: compiler.err.illegal.start.of.type\n2 errors\n");
        fixture("RecordDeclarationSyntaxTest.java",
                "\n\n\n\n\n\n\nclass RecordDeclarationSyntaxTest {\n    record R {} // no header\n}\n");
        checkCompile(true, "RecordDeclarationSyntaxTest.out", "-XDrawDiagnostics", "RecordDeclarationSyntaxTest.java");
    }
}
