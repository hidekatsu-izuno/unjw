// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8203813/WrongReceiverTest.java
class Compilecec23b2a8232Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8203813");
        fixture("WrongReceiverTest.out",
                "WrongReceiverTest.java:10:35: compiler.err.wrong.receiver\n1 error\n");
        fixture("WrongReceiverTest.java",
                "\n\n\n\n\n\n\npublic class WrongReceiverTest {\n    WrongReceiverTest wr;\n    void f(WrongReceiverTest wr.wr) {}\n}\n");
        checkCompile(true, "WrongReceiverTest.out", "-XDrawDiagnostics", "WrongReceiverTest.java");
    }
}
