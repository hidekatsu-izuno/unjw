// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6467183/T6467183a.java
class Compile7bf2ee2eb888Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6467183");
        fixture("T6467183a.out",
                "T6467183a.java:16:26: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), T6467183a<T>.B, T6467183a<T>.A<T>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T6467183a.java",
                "\n\n\n\n\n\n\n\nclass T6467183a<T> {\n\n    class A<S> {}\n    class B extends A<Integer> {}\n    class C<X> extends A<X> {}\n\n    void cast1(B b) {\n        Object o = (A<T>)b;\n    }\n\n    void cast2(B b) {\n        Object o = (A<? extends Number>)b;\n    }\n\n    void cast3(A<Integer> a) {\n        Object o = (C<? extends Number>)a;\n    }\n\n    void cast4(A<Integer> a) {\n        Object o = (C<? extends Integer>)a;\n    }\n}\n");
        checkCompile(true, "T6467183a.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "T6467183a.java");
    }
}
