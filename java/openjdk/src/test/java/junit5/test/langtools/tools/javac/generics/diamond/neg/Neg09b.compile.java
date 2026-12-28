// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg09b.java
class Compilec933c87a3f35Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg09b.out",
                "Neg09b.java:15:34: compiler.err.cant.apply.diamond.1: Neg09b.Nested<X>, (compiler.misc.feature.not.supported.in.source: (compiler.misc.feature.diamond.and.anon.class), 8, 9)\n1 error\n");
        fixture("Neg09b.java",
                "\n\n\n\n\n\n\n\n\nclass Neg09b {\n\n    static class Nested<X> {}\n\n    void testSimple() {\n        Nested<?> m2 = new Nested<>() {};\n    }\n\n}\n");
        checkCompile(true, "Neg09b.out", "Neg09b.java", "--release", "8", "-XDrawDiagnostics", "-Xlint:-options");
    }
}
