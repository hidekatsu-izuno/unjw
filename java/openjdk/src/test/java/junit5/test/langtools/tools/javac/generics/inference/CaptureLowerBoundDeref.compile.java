// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/CaptureLowerBoundDeref.java
class Compile1c73497f7e47Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("CaptureLowerBoundDeref.out",
                "CaptureLowerBoundDeref.java:22:19: compiler.err.cant.apply.symbol: kindname.method, take, compiler.misc.type.captureof: 1, ?, java.lang.Object, kindname.interface, CaptureLowerBoundDeref.K<T>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Object, compiler.misc.type.captureof: 1, ?))\n1 error\n");
        fixture("CaptureLowerBoundDeref.java",
                "\n\n\n\n\n\n\n\nclass CaptureLowerBoundDeref {\n\n    interface Wrapper<T> {\n        I<T> get();\n    }\n\n    interface I<T> {}\n\n    interface K<T> { void take(T arg); }\n\n    <T> K<T> m(I<? extends T> arg) { return null; }\n\n    void test(Wrapper<?> w) {\n        m(w.get()).take(new Object());\n    }\n}");
        checkCompile(true, "CaptureLowerBoundDeref.out", "-XDrawDiagnostics", "CaptureLowerBoundDeref.java");
    }
}
