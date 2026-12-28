// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg08.java
class Compile4b62d4bbea35Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg08.out",
                "Neg08.java:15:12: compiler.err.override.weaker.access: (compiler.misc.cant.implement: m(), Neg08.C1, m(), Neg08.I), public\nNeg08.java:18:14: compiler.err.override.weaker.access: (compiler.misc.cant.implement: m(), Neg08.C3, m(), Neg08.I), public\n2 errors\n");
        fixture("Neg08.java",
                "\n\n\n\n\nclass Neg08 {\n    interface I {\n        default void m() { }\n    }\n\n    static class C1 {\n        void m() { } //weaker modifier\n    }\n\n    static class C2 extends C1 implements I { }\n\n    static class C3 implements I {\n        void m() { } //weaker modifier\n    }\n}\n");
        checkCompile(true, "Neg08.out", "-XDrawDiagnostics", "Neg08.java");
    }
}
