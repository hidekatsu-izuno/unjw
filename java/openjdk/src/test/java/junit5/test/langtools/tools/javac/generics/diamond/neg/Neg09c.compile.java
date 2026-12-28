// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg09c.java
class Compile98dbbbb1afaaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg09c.out",
                "Neg09c.java:14:39: compiler.err.cant.apply.diamond.1: Neg09c.Member<X>, (compiler.misc.feature.not.supported.in.source: (compiler.misc.feature.diamond.and.anon.class), 8, 9)\n1 error\n");
        fixture("Neg09c.java",
                "\n\n\n\n\n\n\n\n\nclass Neg09c {\n    class Member<X> {}\n\n    void testQualified() {\n        Member<?> m1 = this.new Member<>() {};\n    }\n}\n");
        checkCompile(true, "Neg09c.out", "Neg09c.java", "--release", "8", "-XDrawDiagnostics", "-Xlint:-options");
    }
}
