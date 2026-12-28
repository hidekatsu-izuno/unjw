// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver08.java
class Compile00bf35f94ae5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver08.out",
                "FailOver08.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver08.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n    Integer x = 1;\n    { while (x) {}; }\n}\n");
        checkCompile(true, "FailOver08.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver08.java");
    }
}
