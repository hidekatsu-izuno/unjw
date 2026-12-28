// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8326204b.java
class Compile2cab13ee5a55Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8326204b.out",
                "T8326204b.java:10:36: compiler.err.invalid.yield\n1 error\n");
        fixture("T8326204b.java",
                "import java.util.Map;\n\n\n\n\n\n\n\npublic class T8326204b {\n    private static void t(int i) { yield((Map<String, String>) null, 2); }\n\n    private static void yield(Map<String, String> m, int j) { }\n}\n");
        checkCompile(true, "T8326204b.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "T8326204b.java");
    }
}
