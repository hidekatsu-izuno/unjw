// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg15.java
class Compile361a96b3240aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg15.out",
                "Neg15.java:12:31: compiler.err.illegal.default.super.call: Neg15.K, (compiler.misc.overridden.default: m(), Neg15.J)\n1 error\n");
        fixture("Neg15.java",
                "\n\n\n\n\nclass Neg15 {\n    interface I { default void m() {  } }\n    interface J extends I { default void m() {  } }\n    interface K extends I {}\n\n    static class C implements J, K {\n        void foo() { K.super.m(); }\n    }\n}\n");
        checkCompile(true, "Neg15.out", "-XDrawDiagnostics", "Neg15.java");
    }
}
