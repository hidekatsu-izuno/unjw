// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver09.java
class Compilea8cfd5510269Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver09.out",
                "FailOver09.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver09.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n    Integer x = 1;\n    { for (x = 0 ; x ; x++) {}; }\n}\n");
        checkCompile(true, "FailOver09.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver09.java");
    }
}
