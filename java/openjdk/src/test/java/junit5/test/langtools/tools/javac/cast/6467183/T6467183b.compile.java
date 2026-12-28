// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6467183/T6467183b.java
class Compile39a4382aad17Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6467183");
        fixture("T6467183b.out",
                "T6467183b.java:15:42: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), T6665356b<T>.A<compiler.misc.type.captureof: 1, ? extends java.lang.Number>, T6665356b<T>.B<? extends java.lang.Integer>\n1 warning\n");
        fixture("T6467183b.java",
                "\n\n\n\n\n\n\n\nclass T6665356b<T> {\n\n    class A<S> {}\n    class B<X> extends A<X> {}\n\n    void cast(A<? extends Number> a) {\n        Object o = (B<? extends Integer>)a;\n    }\n}\n");
        checkCompile(false, "T6467183b.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T6467183b.java");
    }
}
