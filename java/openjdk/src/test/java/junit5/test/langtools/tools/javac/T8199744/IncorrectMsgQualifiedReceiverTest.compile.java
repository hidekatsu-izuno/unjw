// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8199744/IncorrectMsgQualifiedReceiverTest.java
class Compile4b54c647be2dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8199744");
        fixture("IncorrectMsgQualifiedReceiverTest.out",
                "IncorrectMsgQualifiedReceiverTest.java:9:91: compiler.err.this.as.identifier\nIncorrectMsgQualifiedReceiverTest.java:10:91: compiler.err.this.as.identifier\n2 errors\n");
        fixture("IncorrectMsgQualifiedReceiverTest.java",
                "\n\n\n\n\n\n\nclass IncorrectMsgQualifiedReceiverTest {\n    void foo(int any, IncorrectMsgQualifiedReceiverTest IncorrectMsgQualifiedReceiverTest.this) {}\n    void bar(int any, IncorrectMsgQualifiedReceiverTest IncorrectMsgQualifiedReceiverTest.this, int another) {}\n}\n");
        checkCompile(true, "IncorrectMsgQualifiedReceiverTest.out", "-XDrawDiagnostics", "IncorrectMsgQualifiedReceiverTest.java");
    }
}
