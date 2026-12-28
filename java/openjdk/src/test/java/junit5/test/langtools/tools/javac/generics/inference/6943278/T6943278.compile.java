// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6943278/T6943278.java
class Compile3c1f54fdbc31Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6943278");
        fixture("T6943278.out",
                "T6943278.java:7:35: compiler.err.cant.resolve: kindname.class, NonExistentInterface, , \nT6943278.java:9:25: compiler.err.cant.resolve.location: kindname.class, NonExistentInterface, , , (compiler.misc.location: kindname.class, T6943278<X>, null)\n2 errors\n");
        fixture("T6943278.java",
                "\n\n\n\n\n\nclass T6943278<X extends Number & NonExistentInterface> {\n    <X> T6943278<X> m() { return null;}\n    <X extends Number & NonExistentInterface> T6943278<X> m(X x) { return null;}\n    T6943278<?> f1 = m();\n    T6943278<?> f2 = m(\"\");\n}\n");
        checkCompile(true, "T6943278.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T6943278.java");
    }
}
