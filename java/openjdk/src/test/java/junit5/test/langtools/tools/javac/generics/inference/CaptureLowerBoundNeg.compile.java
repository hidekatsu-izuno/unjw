// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/CaptureLowerBoundNeg.java
class Compilec28c33a2fa2cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("CaptureLowerBoundNeg.out",
                "CaptureLowerBoundNeg.java:17:29: compiler.err.cant.apply.symbol: kindname.method, take, compiler.misc.type.captureof: 1, ? extends java.lang.Object, java.lang.Object, kindname.class, CaptureLowerBoundNeg.D<T>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Object, compiler.misc.type.captureof: 1, ? extends java.lang.Object))\n1 error\n");
        fixture("CaptureLowerBoundNeg.java",
                "\n\n\n\n\n\n\n\npublic class CaptureLowerBoundNeg {\n\n    static class D<T> {\n        void take(T arg) {}\n        static <T> D<T> make(Class<? extends T> c) { return new D<T>(); }\n    }\n\n    void test(Object o) {\n        D.make(o.getClass()).take(o);\n    }\n\n}\n");
        checkCompile(true, "CaptureLowerBoundNeg.out", "-XDrawDiagnostics", "CaptureLowerBoundNeg.java");
    }
}
