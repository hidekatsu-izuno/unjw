// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver05.java
class Compiledd6613b41f42Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver05.out",
                "FailOver05.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver05.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n   { for ( Integer x : null) {} }\n}\n");
        checkCompile(true, "FailOver05.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver05.java");
    }
}
