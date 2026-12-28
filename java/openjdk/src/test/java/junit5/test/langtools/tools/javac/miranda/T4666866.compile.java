// OpenJDK 25 compiler fixture: test/langtools/tools/javac/miranda/T4666866.java
class Compilec916988df751Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/miranda");
        fixture("T4666866.out",
                "T4666866.java:10:1: compiler.err.does.not.override.abstract: t, run(), java.lang.Runnable\n1 error\n");
        fixture("T4666866.java",
                "\n\n\n\n\n\n\n\n\nclass t implements Runnable {}\n");
        checkCompile(true, "T4666866.out", "-XDrawDiagnostics", "T4666866.java");
    }
}
