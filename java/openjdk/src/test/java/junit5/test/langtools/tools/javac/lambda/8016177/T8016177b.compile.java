// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8016177/T8016177b.java
class Compile50b80cf77dcaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8016177");
        fixture("T8016177b.out",
                "T8016177b.java:31:19: compiler.err.ref.ambiguous: id2, kindname.method, <U,V>id2(T8016177b.Function<U,V>), T8016177b, kindname.method, <U>id2(T8016177b.ToIntFunction<U>), T8016177b\n1 error\n");
        fixture("T8016177b.java",
                "\n\n\n\n\n\nclass T8016177b {\n    interface ToIntFunction<X> {\n        int m(X x);\n    }\n\n    interface Function<X, Y> {\n        Y m(X x);\n    }\n\n    <U, V> Function<U, V> id(Function<U, V> arg) { return null; }\n\n    <U, V> Function<U, V> id2(Function<U, V> arg) { return null; }\n    <U> ToIntFunction<U> id2(ToIntFunction<U> arg) { return null; }\n\n\n    <X,Y,Z> X f(Y arg, Function<Y, Z> f) { return null; }\n\n    <X,Y,Z> X f2(Y arg, Function<Y, Z> f) { return null; }\n    <X,Y> X f2(Y arg, ToIntFunction<Y> f) { return null; }\n\n    <T> T g(T arg) { return null; }\n\n    void test() {\n        g(f(\"hi\", id(x->1))); //ok\n        g(f(\"hi\", id2(x->1))); //ambiguous\n        g(f2(\"hi\", id(x->1))); //ok\n    }\n}\n");
        checkCompile(true, "T8016177b.out", "-XDrawDiagnostics", "T8016177b.java");
    }
}
