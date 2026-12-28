// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ClassCycle/ClassCycle2a.java
class Compiled4dc2e55274cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ClassCycle");
        fixture("ClassCycle2a.java",
                "\n\n\n\n\n\n\n\n\nclass ClassCycle2b {}\nclass ClassCycle2a extends ClassCycle2b {}\n");
        fixture("ClassCycle2a.out",
                "ClassCycle2b.java:6:1: compiler.err.cyclic.inheritance: ClassCycle2b\n1 error\n");
        fixture("ClassCycle2b.java",
                "/*\n * /nodynamiccopyright/\n * Auxiliary source file for ClassCycle2a.\n */\n\nclass ClassCycle2b extends ClassCycle2a {}\n");
        checkCompile(false, null, "ClassCycle2a.java");
        checkCompile(true, "ClassCycle2a.out", "-XDrawDiagnostics", "ClassCycle2b.java");
    }
}
