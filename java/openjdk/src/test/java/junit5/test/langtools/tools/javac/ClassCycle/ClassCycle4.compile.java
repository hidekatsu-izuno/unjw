// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ClassCycle/ClassCycle4.java
class Compile114c519d8b4fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ClassCycle");
        fixture("ClassCycle4.out",
                "ClassCycle4.java:8:1: compiler.err.cyclic.inheritance: ClassCycle4\n1 error\n");
        fixture("ClassCycle4.java",
                "\n\n\n\n\n\n\ninterface ClassCycle4 extends I1, I2 {}\ninterface I1 extends ClassCycle4 {}\ninterface I2 extends ClassCycle4 {}\n");
        checkCompile(true, "ClassCycle4.out", "-XDrawDiagnostics", "ClassCycle4.java");
    }
}
