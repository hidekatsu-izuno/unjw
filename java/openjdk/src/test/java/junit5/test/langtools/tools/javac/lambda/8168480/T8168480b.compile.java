// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8168480/T8168480b.java
class Compile63d0f979f8ceTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8168480");
        fixture("T8168480b.out",
                "T8168480b.java:11:57: compiler.err.unreachable.stmt\n1 error\n");
        fixture("T8168480b.java",
                "\n\n\n\n\n\n\nimport java.util.function.Supplier;\n\nclass T8168480b {\n   Supplier<Runnable> ssr = () -> () -> { while (true); System.err.println(\"Hello\"); };\n}\n");
        checkCompile(true, "T8168480b.out", "-XDrawDiagnostics", "T8168480b.java");
    }
}
