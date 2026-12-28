// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver14.java
class Compile8a02b937c4c6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver14.out",
                "FailOver14.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver14.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test  {\n\n   { for (Integer x : !x) { } }\n\n}\n");
        checkCompile(true, "FailOver14.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver14.java");
    }
}
