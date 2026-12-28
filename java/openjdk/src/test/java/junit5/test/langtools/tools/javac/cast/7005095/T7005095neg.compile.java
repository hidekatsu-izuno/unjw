// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/7005095/T7005095neg.java
class Compile41f9c5d313aaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/7005095");
        fixture("T7005095neg.out",
                "T7005095neg.java:13:25: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T7005095pos.FooImpl, T7005095pos.Foo<T>)\n1 error\n");
        fixture("T7005095neg.java",
                "\n\n\n\n\n\n\nclass T7005095pos<T extends Integer> {\n    interface Foo<T> {}\n\n    static final class FooImpl implements Foo<String> {}\n\n    Object o = (Foo<T>) new FooImpl();\n}\n");
        checkCompile(true, "T7005095neg.out", "-XDrawDiagnostics", "T7005095neg.java");
    }
}
