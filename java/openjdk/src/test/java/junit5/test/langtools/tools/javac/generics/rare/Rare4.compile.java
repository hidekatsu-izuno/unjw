// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rare/Rare4.java
class Compilefd7e14d50954Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rare");
        fixture("Rare4.out",
                "Rare4.java:20:14: compiler.err.cant.select.static.class.from.param.type\n1 error\n");
        fixture("Rare4.java",
                "\n\n\n\n\n\n\n\n\npackage rare4;\n\nclass A<T> {\n    class B<U> {\n    }\n    static class C<V> {\n    }\n}\n\nclass Main {\n    A<String>.C<String> ac1;\n}\n");
        checkCompile(true, "Rare4.out", "-XDrawDiagnostics", "Rare4.java");
    }
}
