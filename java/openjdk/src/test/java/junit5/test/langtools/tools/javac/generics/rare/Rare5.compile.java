// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/Rare5.java
class Compilee3562e75cefeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare");
        fixture("Rare5.out",
                "Rare5.java:20:14: compiler.err.cant.select.static.class.from.param.type\n1 error\n");
        fixture("Rare5.java",
                "\n\n\n\n\n\n\n\n\npackage rare5;\n\nclass A<T> {\n    class B<U> {\n    }\n    static class C<V> {\n    }\n}\n\nclass Main {\n    A<String>.C ac2;\n}\n");
        checkCompile(true, "Rare5.out", "-XDrawDiagnostics", "Rare5.java");
    }
}
