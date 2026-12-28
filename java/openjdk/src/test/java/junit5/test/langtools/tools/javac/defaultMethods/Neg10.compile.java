// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg10.java
class Compilec6a59f53d90fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg10.out",
                "Neg10.java:15:12: compiler.warn.override.unchecked.thrown: (compiler.misc.cant.implement: m(), Neg10.C1, m(), Neg10.I), java.lang.Exception\nNeg10.java:18:21: compiler.warn.override.unchecked.thrown: (compiler.misc.cant.implement: m(), Neg10.C3, m(), Neg10.I), java.lang.Exception\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("Neg10.java",
                "\n\n\n\n\nclass Neg10 {\n    interface I<X extends Exception> {\n        default void m() throws X { }\n    }\n\n    static class C1 {\n        public void m() throws Exception { } //unchecked (throws) override\n    }\n\n    static class C2<Z extends Exception> extends C1 implements I<Z> { }\n\n    static class C3<Z extends Exception> implements I<Z> {\n        public void m() throws Exception { } //unchecked (throws) override\n    }\n}\n");
        checkCompile(true, "Neg10.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "Neg10.java");
    }
}
