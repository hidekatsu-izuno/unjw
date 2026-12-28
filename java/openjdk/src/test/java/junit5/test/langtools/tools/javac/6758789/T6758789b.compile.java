// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6758789/T6758789b.java
class Compile10858089fc3cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6758789");
        fixture("T6758789b.out",
                "T6758789b.java:16:10: compiler.warn.unchecked.meth.invocation.applied: kindname.method, m, T6758789a.Foo<X>, T6758789a.Foo, kindname.class, T6758789a\nT6758789b.java:16:11: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), T6758789a.Foo, T6758789a.Foo<X>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("T6758789b.java",
                "\n\n\n\n\n\n\n\n\nclass T6758789a {\n    class Foo<T> {}\n\n    <X> void m(Foo<X> foo) {}\n\n    void test() {\n        m(new Foo());\n    }\n}\n");
        checkCompile(true, "T6758789b.out", "-Werror", "-XDrawDiagnostics", "-Xlint:unchecked", "T6758789b.java");
    }
}
