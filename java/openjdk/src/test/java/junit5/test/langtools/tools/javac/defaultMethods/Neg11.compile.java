// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg11.java
class Compileead22685e653Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg11.out",
                "Neg11.java:15:12: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.implement: m(), Neg11.C1, m(), Neg11.I), java.lang.Exception\nNeg11.java:18:21: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.implement: m(), Neg11.C3, m(), Neg11.I), java.lang.Exception\n2 errors\n");
        fixture("Neg11.java",
                "\n\n\n\n\nclass Neg11 {\n    interface I {\n        default void m() { }\n    }\n\n    static class C1 {\n        public void m() throws Exception { } //bad throws\n    }\n\n    static class C2 extends C1 implements I { }\n\n    static class C3 implements I {\n        public void m() throws Exception { } //bad throws\n    }\n}\n");
        checkCompile(true, "Neg11.out", "-XDrawDiagnostics", "Neg11.java");
    }
}
