// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg07.java
class Compile58330a4c0093Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg07.out",
                "Neg07.java:17:27: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg07.Foo), (compiler.misc.incompatible.bounds: X, (compiler.misc.upper.bounds: java.lang.Number), (compiler.misc.lower.bounds: java.lang.String))\nNeg07.java:18:27: compiler.err.cant.apply.diamond.1: (compiler.misc.diamond: Neg07.Foo), (compiler.misc.incompatible.bounds: X, (compiler.misc.upper.bounds: java.lang.Number), (compiler.misc.lower.bounds: java.lang.String))\n2 errors\n");
        fixture("Neg07.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg07 {\n   static class SuperFoo<X> {}\n   static class Foo<X extends Number> extends SuperFoo<X> {\n       Foo(X x) {}\n   }\n\n   SuperFoo<String> sf1 = new Foo<>(\"\");\n   SuperFoo<String> sf2 = new Foo<>(\"\") {};\n}\n");
        checkCompile(true, "Neg07.out", "Neg07.java", "-XDrawDiagnostics");
    }
}
