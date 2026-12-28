// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8173955/MessageForClassTest.java
class Compile7c8d9ebbc854Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8173955");
        fixture("MessageForClassTest.out",
                "MessageForClassTest.java:8:8: compiler.err.class.public.should.be.in.file: kindname.class, MessageForClassTest_\n1 error\n");
        fixture("MessageForClassTest.java",
                "\n\n\n\n\n\n\npublic class MessageForClassTest_ {}\n");
        checkCompile(true, "MessageForClassTest.out", "-XDrawDiagnostics", "MessageForClassTest.java");
    }
}
