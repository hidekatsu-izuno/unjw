// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg05.java
class Compiled3945dfa3c06Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg05.out",
                "Neg05.java:10:40: compiler.err.override.incompatible.ret: (compiler.misc.clashes.with: m(), Neg05.IA3, m(), Neg05.IA2), java.lang.Number, java.lang.Integer\nNeg05.java:12:12: compiler.err.does.not.override.abstract: Neg05.C, m(), Neg05.IA3\n2 errors\n");
        fixture("Neg05.java",
                "\n\n\n\n\n\nclass Neg05 {\n    interface IA1 { default Number m() { return Neg05.m1(this); } }\n    interface IA2 extends IA1 { default Integer m() { return Neg05.m2(this); } }\n    interface IA3 extends IA2 { Number m(); } //error\n\n    static class C implements IA3{}\n\n    static int m1(IA1 a) { return 0; }\n    static int m2(IA2 b) { return 0; }\n}\n");
        checkCompile(true, "Neg05.out", "-XDrawDiagnostics", "Neg05.java");
    }
}
