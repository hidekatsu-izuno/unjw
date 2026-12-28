// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg01.java
class Compilee07e3879af75Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg01.out",
                "Neg01.java:14:12: compiler.err.types.incompatible: Neg01.IA, Neg01.IB, (compiler.misc.incompatible.unrelated.defaults: kindname.class, Neg01.AB, m, , Neg01.IA, Neg01.IB)\n1 error\n");
        fixture("Neg01.java",
                "\n\n\n\n\n\nclass Neg01 {\n    interface IA { default int m() { return Neg01.m1(this); } }\n    interface IB { default int m() { return Neg01.m2(this); } }\n\n    static class A implements IA {}\n    static class B implements IB {}\n\n    static class AB implements IA, IB {}\n\n    static int m1(IA a) { return 0; }\n    static int m2(IB b) { return 0; }\n}\n");
        checkCompile(true, "Neg01.out", "-XDrawDiagnostics", "Neg01.java");
    }
}
