// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T7042623.java
class Compilefcbdf209d8bbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T7042623.out",
                "T7042623.java:10:2: compiler.err.cant.resolve: kindname.class, Undefined1, , \n1 error\n");
        fixture("T7042623.java",
                "\n\n\n\n\n\n\n@interface Defined2 {}\n\n@Undefined1(@Defined2)\nclass Test1{}\n\n");
        checkCompile(true, "T7042623.out", "-XDrawDiagnostics", "-XDdev", "T7042623.java");
    }
}
