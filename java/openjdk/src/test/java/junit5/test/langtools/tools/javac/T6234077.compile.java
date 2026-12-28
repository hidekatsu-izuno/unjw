// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6234077.java
class Compilea236b6b6546dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6234077.out",
                "T6234077.java:7:8: compiler.err.class.public.should.be.in.file: kindname.class, Foo\n1 error\n");
        fixture("T6234077.java",
                "\n\n\n\n\n\npublic class Foo { }\n");
        checkCompile(true, "T6234077.out", "-XDrawDiagnostics", "T6234077.java");
    }
}
