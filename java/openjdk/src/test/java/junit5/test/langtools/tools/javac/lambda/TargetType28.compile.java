// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType28.java
class Compilea8df1cc428a4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType28.out",
                "TargetType28.java:20:32: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.upper.bounds: java.lang.Object,java.lang.Number))\n1 error\n");
        fixture("TargetType28.java",
                "\n\n\n\n\n\n\n\nclass TargetType28 {\n    static class SuperFoo<X> {}\n\n    static class Foo<X extends Number> extends SuperFoo<X> {}\n\n    interface A<X, Y> {\n       SuperFoo<Y> m(X x);\n    }\n\n    <Z, R> SuperFoo<R> apply(A<Z, R> ax, Z x) { return null; }\n\n    SuperFoo<String> ls = apply(x-> new Foo<>(), 1);\n    SuperFoo<Integer> li = apply(x-> new Foo<>(), 1);\n    SuperFoo<?> lw = apply(x-> new Foo<>(), 1);\n}\n");
        checkCompile(true, "TargetType28.out", "-XDrawDiagnostics", "TargetType28.java");
    }
}
