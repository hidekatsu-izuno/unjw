// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6638712/T6638712e.java
class Compilec2ac9b5ac287Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6638712");
        fixture("T6638712e.out",
                "T6638712e.java:17:27: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: X, (compiler.misc.eq.bounds: java.lang.Object), (compiler.misc.upper.bounds: java.lang.Boolean,java.lang.Object))\n1 error\n");
        fixture("T6638712e.java",
                "\n\n\n\n\n\n\n\nclass T6638712e {\n\n    static class Foo<A, B> {\n        <X> Foo<X, B> m(Foo<? super X, ? extends A> foo) { return null;}\n    }\n\n    static class Test {\n        Foo<Object, String> test(Foo<Boolean, String> foo1, Foo<Boolean, Boolean> foo2) {\n             return foo1.m(foo2);\n        }\n    }\n}\n");
        checkCompile(true, "T6638712e.out", "-XDrawDiagnostics", "T6638712e.java");
    }
}
