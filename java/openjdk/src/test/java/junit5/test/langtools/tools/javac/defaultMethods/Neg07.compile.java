// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg07.java
class Compile9d6b31194a70Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg07.out",
                "Neg07.java:16:12: compiler.err.override.incompatible.ret: (compiler.misc.cant.implement: m(), Neg07.C1, m(), Neg07.I), void, int\nNeg07.java:19:21: compiler.err.override.incompatible.ret: (compiler.misc.cant.implement: m(), Neg07.C3, m(), Neg07.I), void, int\n2 errors\n");
        fixture("Neg07.java",
                "\n\n\n\n\n\nclass Neg07 {\n    interface I {\n        default int m() { return 1; }\n    }\n\n    static class C1 {\n        public void m() { } //incompatible return\n    }\n\n    static class C2 extends C1 implements I { }\n\n    static class C3 implements I {\n        public void m() { } //incompatible return\n    }\n}\n");
        checkCompile(true, "Neg07.out", "-XDrawDiagnostics", "Neg07.java");
    }
}
