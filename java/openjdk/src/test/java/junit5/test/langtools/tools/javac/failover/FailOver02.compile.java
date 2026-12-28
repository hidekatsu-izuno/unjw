// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver02.java
class Compilef30a73afc99fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver02.out",
                "FailOver02.java:10:1: compiler.err.does.not.override.abstract: Test, close(), java.lang.AutoCloseable\nFailOver02.java:12:9: compiler.err.cant.resolve.location.args: kindname.method, close, , , (compiler.misc.location: kindname.class, Test, null)\n2 errors\n");
        fixture("FailOver02.java",
                "\n\n\n\n\n\n\n\n\nclass Test implements AutoCloseable {\n    void test() {\n        try(Test t = null) {}\n    }\n}\n");
        checkCompile(true, "FailOver02.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver02.java");
    }
}
