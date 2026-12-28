// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg02.java
class Compilee8efa247563fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg02.out",
                "Neg02.java:16:13: compiler.err.types.incompatible: Neg02.A, Neg02.B, (compiler.misc.incompatible.unrelated.defaults: kindname.class, Neg02.X, m, , Neg02.A, Neg02.B)\n1 error\n");
        fixture("Neg02.java",
                "\n\n\n\n\n\nclass Neg02 {\n     interface A {\n         default void m() { Neg02.impl(this); }\n     }\n\n     interface B {\n         default void m() { Neg02.impl(this); }\n     }\n\n     static class X implements A, B { } //error\n\n     void test(X x) {\n         x.m();\n         ((A)x).m();\n         ((B)x).m();\n     }\n\n     static void impl(A a) { }\n     static void impl(B b) { }\n}\n");
        checkCompile(true, "Neg02.out", "-XDrawDiagnostics", "Neg02.java");
    }
}
