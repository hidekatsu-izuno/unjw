// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/FinalReceiverTest.java
class Compile576d54b9d9d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations");
        fixture("FinalReceiverTest.out",
                "FinalReceiverTest.java:11:43: compiler.err.mod.not.allowed.here: final\n1 error\n");
        fixture("FinalReceiverTest.java",
                "\n\n\n\n\n\n\nclass FinalReceiverTest {\n    void m() {\n        class Inner {\n            Inner(final FinalReceiverTest FinalReceiverTest.this) {}\n        }\n    }\n}\n");
        checkCompile(true, "FinalReceiverTest.out", "-XDrawDiagnostics", "FinalReceiverTest.java");
    }
}
