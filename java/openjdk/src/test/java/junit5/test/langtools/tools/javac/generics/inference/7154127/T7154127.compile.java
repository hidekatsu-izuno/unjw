// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/7154127/T7154127.java
class Compile3fba106d527aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/7154127");
        fixture("T7154127.java",
                "\n\n\n\n\n\nclass T7154127 {\n\n    static class B<V> {}\n\n    static class D extends B<E> {}\n    static class E extends B<D> {}\n\n    static class Triple<U,V,W> { }\n\n    static <T, Y extends B<U>, U extends B<Y>> Triple<T, Y, U> m() { return null; }\n\n    void test() {\n       Triple<B, ? extends D, ? extends E> t = m();\n    }\n}\n");
        checkCompile(false, null, "T7154127.java");
    }
}
