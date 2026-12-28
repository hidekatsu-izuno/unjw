// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8173955/MessageForInterfaceTest.java
class Compilef93030967b02Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8173955");
        fixture("MessageForInterfaceTest.out",
                "MessageForInterfaceTest.java:8:8: compiler.err.class.public.should.be.in.file: kindname.interface, MessageForInterfaceTest_\n1 error\n");
        fixture("MessageForInterfaceTest.java",
                "\n\n\n\n\n\n\npublic interface MessageForInterfaceTest_ {}\n");
        checkCompile(true, "MessageForInterfaceTest.out", "-XDrawDiagnostics", "MessageForInterfaceTest.java");
    }
}
