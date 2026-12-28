// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver10.java
class Compilec50866a0c4ffTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver10.out",
                "FailOver10.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver10.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n\n    boolean cond;\n\n    { Object o = null; }\n}\n");
        checkCompile(true, "FailOver10.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver10.java");
    }
}
