// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver07.java
class Compile3342d767bf32Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver07.out",
                "FailOver07.java:10:1: compiler.err.cyclic.inheritance: Test\n1 error\n");
        fixture("FailOver07.java",
                "\n\n\n\n\n\n\n\n\nclass Test extends Test {\n    Integer x = 1;\n    { do {} while (x); }\n}\n");
        checkCompile(true, "FailOver07.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver07.java");
    }
}
