// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/ParserRecovery.java
class Compile72b7a45d74f8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("ParserRecovery.out",
                "ParserRecovery.java:10:39: compiler.err.expected2: :, ->\nParserRecovery.java:13:31: compiler.err.expected2: :, ->\n2 errors\n");
        fixture("ParserRecovery.java",
                "\n\n\n\n\n\n\npublic class ParserRecovery {\n    void t1(int e) {\n         int i = switch (e) { case any; };\n    }\n    void t2(int e) {\n         switch (e) { case any; }\n    }\n}\n");
        checkCompile(true, "ParserRecovery.out", "-XDrawDiagnostics", "ParserRecovery.java");
    }
}
