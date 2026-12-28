// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T5003235/T5003235c.java
class Compile831b67a2dbd5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T5003235");
        fixture("T5003235c.out",
                "T5003235c.java:15:26: compiler.err.report.access: T5003235c.B, private, T5003235c\n1 error\n");
        fixture("T5003235c.java",
                "\n\n\n\n\n\n\n\nclass T5003235c {\n    private static class B {\n        static class Inner {}\n    }\n}\n\nclass C extends T5003235c.B.Inner {}\n");
        checkCompile(true, "T5003235c.out", "-XDrawDiagnostics", "T5003235c.java");
    }
}
