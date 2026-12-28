// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8173955/MessageForEnumTest.java
class Compileb36e3130f889Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8173955");
        fixture("MessageForEnumTest.out",
                "MessageForEnumTest.java:8:8: compiler.err.class.public.should.be.in.file: kindname.enum, MessageForEnumTest_\n1 error\n");
        fixture("MessageForEnumTest.java",
                "\n\n\n\n\n\n\npublic enum MessageForEnumTest_ {}\n");
        checkCompile(true, "MessageForEnumTest.out", "-XDrawDiagnostics", "MessageForEnumTest.java");
    }
}
