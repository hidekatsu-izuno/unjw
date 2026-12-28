// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TextBlockIllegalEscape.java
class Compile6902e67698f3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("TextBlockIllegalEscape.out",
                "TextBlockIllegalEscape.java:11:13: compiler.err.illegal.esc.char\n1 error\n");
        fixture("TextBlockIllegalEscape.java",
                "\n\n\n\n\n\n\npublic class TextBlockIllegalEscape {\n    static void test() {\n        EQ(\"\"\"\n           \\!\n           \"\"\", \"\");\n    }\n}\n");
        checkCompile(true, "TextBlockIllegalEscape.out", "-XDrawDiagnostics", "TextBlockIllegalEscape.java");
    }
}
