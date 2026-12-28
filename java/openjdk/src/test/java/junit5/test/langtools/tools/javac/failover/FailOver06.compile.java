// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver06.java
class Compile3e6e18636d9cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver06.out",
                "FailOver06.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver06.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n    Inference x = 1;\n    { if (x == 1) { } else { } }\n}\n");
        checkCompile(true, "FailOver06.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver06.java");
    }
}
