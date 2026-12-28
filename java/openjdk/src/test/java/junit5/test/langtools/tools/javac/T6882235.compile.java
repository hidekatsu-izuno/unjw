// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6882235.java
class Compile791c8b1e2399Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6882235.out",
                "T6882235.java:10:13: compiler.err.illegal.start.of.expr\nT6882235.java:11:15: compiler.err.malformed.fp.lit\nT6882235.java:11:18: compiler.err.illegal.start.of.expr\nT6882235.java:12:13: compiler.err.illegal.start.of.expr\n4 errors\n");
        fixture("T6882235.java",
                "\n\n\n\n\n\n\n\nclass T6882235 {\n    int i = ;           // invalid expression\n    float f = 0e*;      // invalid exponent, should not crash compiler\n    int j = ;           // invalid expression\n}\n");
        checkCompile(true, "T6882235.out", "-XDrawDiagnostics", "T6882235.java");
    }
}
