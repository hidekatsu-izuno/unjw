// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg14.java
class Compile87fce1ab4fd4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg14.out",
                "Neg14.java:10:14: compiler.err.types.incompatible: Neg14.IB, Neg14.IA, (compiler.misc.incompatible.abstract.default: kindname.class, Neg14.AB, m, , Neg14.IB, Neg14.IA)\n1 error\n");
        fixture("Neg14.java",
                "\n\n\n\n\nclass Neg14 {\n    interface IA { int m(); }\n    interface IB { default int m() { return 1; } }\n\n    abstract class AB implements IA, IB {}\n}\n");
        checkCompile(true, "Neg14.out", "-XDrawDiagnostics", "Neg14.java");
    }
}
