// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/Rare3.java
class Compile15b9f483ebd6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare");
        fixture("Rare3.out",
                "Rare3.java:20:8: compiler.err.improperly.formed.type.inner.raw.param\n1 error\n");
        fixture("Rare3.java",
                "\n\n\n\n\n\n\n\n\npackage rare3;\n\nclass A<T> {\n    class B<U> {\n    }\n    static class C<V> {\n    }\n}\n\nclass Main {\n    A.B<String> ab2;\n}\n");
        checkCompile(true, "Rare3.out", "-XDrawDiagnostics", "Rare3.java");
    }
}
