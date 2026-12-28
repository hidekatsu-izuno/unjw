// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6207386/T6207386.java
class Compilebecd1aa801baTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6207386");
        fixture("T6207386.out",
                "T6207386.java:13:30: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: X, T6207386.F<? super X>)\n1 error\n");
        fixture("T6207386.java",
                "\n\n\n\n\n\n\n\npublic class T6207386 {\n    static class F<T> {}\n    static class C<X extends F<F<? super X>>> {\n        C(X x) {\n            F<? super X> f = x;\n        }\n    }\n}\n");
        checkCompile(true, "T6207386.out", "-XDrawDiagnostics", "T6207386.java");
    }
}
