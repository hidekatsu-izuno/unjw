// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/6967002/T6967002.java
class Compile1ab5535b9ff2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/6967002");
        fixture("T6967002.out",
                "T6967002.java:10:22: compiler.err.expected2: ')', ','\n1 error\n");
        fixture("T6967002.java",
                "\n\n\n\n\n\n\nclass Test {\n   private static void m(byte[] octets) {\n      return m(octets..., ?);\n   }\n}\n");
        checkCompile(true, "T6967002.out", "-XDrawDiagnostics", "T6967002.java");
    }
}
