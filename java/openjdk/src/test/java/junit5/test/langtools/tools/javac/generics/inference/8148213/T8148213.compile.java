// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8148213/T8148213.java
class Compile95579e838363Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8148213");
        fixture("T8148213.out",
                "T8148213.java:28:14: compiler.warn.unchecked.meth.invocation.applied: kindname.method, n, T8148213.R<E>, T8148213.R, kindname.interface, T8148213.T\nT8148213.java:28:18: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), T8148213.R, T8148213.R<E>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("T8148213.java",
                "\n\n\n\n\n\n\n\nabstract class T8148213 {\n\n    interface R<E> { }\n\n    interface Q<T> { }\n\n    interface T {\n        <E> Q<E> n(R<E> r);\n    }\n\n    abstract <T> T isA(Class<T> t);\n\n    abstract <T> S<T> w(T t);\n\n    interface S<T> {\n        S<T> t(T value);\n    }\n\n    void f(T t, Q<String> q) {\n        w(t.n(isA(R.class))).t(q);\n    }\n}\n");
        checkCompile(true, "T8148213.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "T8148213.java");
    }
}
