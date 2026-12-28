// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8019824/T8019824.java
class Compile0bdb1484f45bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8019824");
        fixture("T8019824.out",
                "T8019824.java:9:25: compiler.err.cant.apply.symbol: kindname.method, make, java.lang.Class<C>, java.lang.Class<compiler.misc.type.captureof: 1, ? extends T8019824.Foo<?,?>>, kindname.class, T8019824, (compiler.misc.incompatible.bounds: C, (compiler.misc.eq.bounds: compiler.misc.type.captureof: 1, ? extends T8019824.Foo<?,?>), (compiler.misc.upper.bounds: T8019824.Foo<A,B>))\n1 error\n");
        fixture("T8019824.java",
                "\n\n\n\n\n\nclass T8019824 {\n    void test(Class<? extends Foo<?, ?>> cls) {\n        Foo<?, ?> foo = make(cls);\n    }\n\n    <A, B, C extends Foo<A, B>> Foo<A, B> make(Class<C> cls) { return null; }\n\n    interface Foo<A, B> {}\n}\n");
        checkCompile(true, "T8019824.out", "-XDrawDiagnostics", "T8019824.java");
    }
}
