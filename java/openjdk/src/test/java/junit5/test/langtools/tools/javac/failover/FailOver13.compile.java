// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver13.java
class Compilec78d5f845fafTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver13.out",
                "FailOver13.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver13.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n\n    Integer x = 1;\n\n    { x = (Object)o; }\n}\n");
        checkCompile(true, "FailOver13.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver13.java");
    }
}
