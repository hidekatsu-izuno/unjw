// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg03.java
class Compile9121e6f103aeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg03.out",
                "Neg03.java:26:12: compiler.err.does.not.override.abstract: Neg03.Y, m(), Neg03.D\nNeg03.java:32:12: compiler.err.does.not.override.abstract: Neg03.W, m(), Neg03.D\nNeg03.java:34:12: compiler.err.does.not.override.abstract: Neg03.Z, m(), Neg03.D\n3 errors\n");
        fixture("Neg03.java",
                "\n\n\n\n\n\nclass Neg03 {\n    interface A {\n        default void m() { Neg03.one(this); }\n    }\n\n    interface B {\n        default void m() { Neg03.two(this); }\n    }\n\n    interface C extends A, B {\n        default void m() { Neg03.one(this); }\n    }\n\n    static class X implements C, A { } //ok - ignore extraneous remix of A\n\n    interface D extends A, B {\n      void m();  // ok - m() is not reabstracted!\n    }\n\n    static class Y implements D, A { } // invalid - abstract D.m()\n\n    interface E extends A {\n        void m();  // reabstraction of m()\n    }\n\n    static class W implements D, E { } // invalid - abstracts D.m()/E.m()\n\n    static class Z implements D, A, B { } // invalid - abstract D.m()\n\n    static void one(Object a) {  }\n    static void two(Object a) {  }\n}\n");
        checkCompile(true, "Neg03.out", "-XDrawDiagnostics", "Neg03.java");
    }
}
