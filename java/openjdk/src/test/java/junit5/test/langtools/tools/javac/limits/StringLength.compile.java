// OpenJDK 25 compiler fixture: test/langtools/tools/javac/limits/StringLength.java
class Compilec6e49d228358Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/limits");
        fixture("StringLength.out",
                "StringLength.java:22:37: compiler.err.limit.string\n1 error\n");
        fixture("StringLength.java",
                "\n\n\n\n\n\n\n\n\nclass StringLength {\n    public static final String l5e0 = \"abcde\";\n    public static final String l1e1 = l5e0 + l5e0;\n    public static final String l3e1 = l1e1 + l1e1 + l1e1;\n    public static final String l1e2 = l3e1 + l3e1 + l3e1 + l1e1;\n    public static final String l5e2 = l1e2 + l1e2 + l1e2 + l1e2 + l1e2;\n    public static final String l1e3 = l5e2 + l5e2;\n    public static final String l5e3 = l1e3 + l1e3 + l1e3 + l1e3 + l1e3;\n    public static final String l1e4 = l5e3 + l5e3;\n    public static final String l6e4 = l1e4 + l1e4 + l1e4 + l1e4 + l1e4 + l1e4;\n\n    public static final String l65530 = l6e4 + l5e3 + l5e2 + l3e1;\n    public static String X = l65530 + \"abcdef\"; // length 65536\n}\n");
        checkCompile(true, "StringLength.out", "-XDrawDiagnostics", "StringLength.java");
    }
}
