// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver04.java
class Compile94b117a0eda8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver04.out",
                "FailOver04.java:11:10: compiler.err.cant.resolve.location: kindname.class, Unknown, , , (compiler.misc.location: kindname.class, Test, null)\n1 error\n");
        fixture("FailOver04.java",
                "\n\n\n\n\n\n\n\n\nclass Test {\n   { new Unknown() {}; }\n}\n");
        checkCompile(true, "FailOver04.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver04.java");
    }
}
