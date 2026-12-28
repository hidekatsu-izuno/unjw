// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver03.java
class Compile6422539d9053Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver03.out",
                "FailOver03.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver03.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n   Test i;\n}\n");
        checkCompile(true, "FailOver03.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver03.java");
    }
}
