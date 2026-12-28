// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6407257.java
class Compile5e59d29e049bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6407257.out",
                "T6407257.java:9:1: compiler.err.cyclic.inheritance: T6407257a\n1 error\n");
        fixture("T6407257.java",
                "\n\n\n\n\n\n\n\nclass T6407257a extends T6407257a {}\n\npublic class T6407257 extends T6407257a {\n}\n");
        checkCompile(true, "T6407257.out", "-XDrawDiagnostics", "T6407257.java");
    }
}
