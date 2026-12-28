// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/Rare2.java
class Compilef99c811bfda5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare");
        fixture("Rare2.out",
                "Rare2.java:20:14: compiler.err.improperly.formed.type.param.missing\n1 error\n");
        fixture("Rare2.java",
                "\n\n\n\n\n\n\n\n\npackage rare2;\n\nclass A<T> {\n    class B<U> {\n    }\n    static class C<V> {\n    }\n}\n\nclass Main {\n    A<String>.B ab1;\n}\n");
        checkCompile(true, "Rare2.out", "-XDrawDiagnostics", "Rare2.java");
    }
}
