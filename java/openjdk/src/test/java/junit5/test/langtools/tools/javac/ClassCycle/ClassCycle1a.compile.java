// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ClassCycle/ClassCycle1a.java
class Compile83f7ca143639Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ClassCycle");
        fixture("ClassCycle1a.java",
                "\n\n\n\n\n\n\n\n\ninterface ClassCycle1b {}\ninterface ClassCycle1a extends ClassCycle1b {}\n");
        fixture("ClassCycle1a.out",
                "ClassCycle1b.java:6:1: compiler.err.cyclic.inheritance: ClassCycle1b\n1 error\n");
        fixture("ClassCycle1b.java",
                "/*\n * /nodynamiccopyright/\n * Auxiliary source file for ClassCycle1a.\n */\n\ninterface ClassCycle1b extends ClassCycle1a {}\n");
        checkCompile(false, null, "ClassCycle1a.java");
        checkCompile(true, "ClassCycle1a.out", "-XDrawDiagnostics", "ClassCycle1b.java");
    }
}
