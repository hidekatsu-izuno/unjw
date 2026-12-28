// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg04.java
class Compilea98df6a55c8dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg04.out",
                "Neg04.java:9:48: compiler.err.override.incompatible.ret: (compiler.misc.clashes.with: m(), Neg04.IA2, m(), Neg04.IA1), java.lang.Number, java.lang.Integer\n1 error\n");
        fixture("Neg04.java",
                "\n\n\n\n\n\nclass Neg04 {\n    interface IA1 { Integer m(); }\n    interface IA2 extends IA1 { default Number m() { return Neg04.m(this); } } //error\n\n    abstract class C implements IA1, IA2 {}\n\n    static int m(IA2 a) { return 0; }\n}\n");
        checkCompile(true, "Neg04.out", "-XDrawDiagnostics", "Neg04.java");
    }
}
