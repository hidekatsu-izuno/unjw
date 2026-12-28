// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/neg/Capture.java
class Compilecefa719f5524Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/neg");
        fixture("Capture.out",
                "Capture.java:14:9: compiler.err.cant.apply.symbol: kindname.method, f4, X<X<T>>, X<X<? extends java.lang.Number>>, kindname.class, Capture, (compiler.misc.infer.no.conforming.assignment.exists: T, (compiler.misc.inconvertible.types: X<X<? extends java.lang.Number>>, X<X<T>>))\n1 error\n");
        fixture("Capture.java",
                "\n\n\n\n\n\n\n\n\nclass X<T> {}\n\nclass Capture {\n    void f(X<X<? extends Number>> x) {\n        f4(x);\n    }\n\n    <T> void f4(X<X<T>> x) {}\n}\n");
        checkCompile(true, "Capture.out", "-XDrawDiagnostics", "Capture.java");
    }
}
