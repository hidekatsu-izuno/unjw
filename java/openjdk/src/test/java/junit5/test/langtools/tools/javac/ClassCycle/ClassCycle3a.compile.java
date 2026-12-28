// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ClassCycle/ClassCycle3a.java
class Compile639ee9c50db0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ClassCycle");
        fixture("ClassCycle3a.java",
                "\n\n\n\n\n\n\n\n\ninterface ClassCycle3b {}\nclass ClassCycle3a implements ClassCycle3b {}\n");
        fixture("ClassCycle3a.out",
                "ClassCycle3b.java:6:1: compiler.err.cyclic.inheritance: ClassCycle3b\n1 error\n");
        fixture("ClassCycle3b.java",
                "/*\n * /nodynamiccopyright/\n * Auxiliary source file for ClassCycle3a.\n */\n\nclass ClassCycle3b extends ClassCycle3a {\n    class T1 extends T2 {}\n}\n");
        checkCompile(false, null, "ClassCycle3a.java");
        checkCompile(true, "ClassCycle3a.out", "-XDrawDiagnostics", "ClassCycle3b.java");
    }
}
