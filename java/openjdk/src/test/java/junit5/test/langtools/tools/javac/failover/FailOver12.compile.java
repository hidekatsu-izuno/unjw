// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver12.java
class Compile8270ece98918Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver12.out",
                "FailOver12.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver12.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n\n    Integer x = 1;\n\n    { try {} catch (Exception e) {} }\n}\n");
        checkCompile(true, "FailOver12.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver12.java");
    }
}
