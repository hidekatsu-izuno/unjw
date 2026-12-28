// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver11.java
class Compile03d60d3a767aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver11.out",
                "FailOver11.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver11.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n\n    boolean cond;\n\n    void m(Object o) {}\n\n    { m(cond ? null : null); }\n}\n");
        checkCompile(true, "FailOver11.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver11.java");
    }
}
