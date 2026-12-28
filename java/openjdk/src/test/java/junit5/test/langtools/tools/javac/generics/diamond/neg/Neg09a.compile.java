// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg09a.java
class Compiled31cabc9cdb3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg09a.out",
                "Neg09a.java:14:34: compiler.err.cant.apply.diamond.1: Neg09a.Member<X>, (compiler.misc.feature.not.supported.in.source: (compiler.misc.feature.diamond.and.anon.class), 8, 9)\n1 error\n");
        fixture("Neg09a.java",
                "\n\n\n\n\n\n\n\n\nclass Neg09a {\n    class Member<X> {}\n\n    void testSimple() {\n        Member<?> m1 = new Member<>() {};\n    }\n}\n");
        checkCompile(true, "Neg09a.out", "Neg09a.java", "--release", "8", "-XDrawDiagnostics", "-Xlint:-options");
    }
}
