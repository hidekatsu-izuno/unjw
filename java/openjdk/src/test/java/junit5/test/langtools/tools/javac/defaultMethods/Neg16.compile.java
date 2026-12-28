// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg16.java
class Compile9cfd9a57edccTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg16.out",
                "Neg16.java:11:23: compiler.err.illegal.default.super.call: Neg16.I, (compiler.misc.redundant.supertype: Neg16.I, Neg16.J)\n1 error\n");
        fixture("Neg16.java",
                "\n\n\n\n\nclass Neg16 {\n    interface I { default void m() {  } }\n    interface J extends I { default void m() {  } }\n\n    static class C implements I, J {\n        void foo() { I.super.m(); }\n    }\n}\n");
        checkCompile(true, "Neg16.out", "-XDrawDiagnostics", "Neg16.java");
    }
}
