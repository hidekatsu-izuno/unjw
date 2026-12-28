// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg09d.java
class Compiledd7492816b5fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg09d.out",
                "Neg09d.java:15:33: compiler.err.doesnt.exist: Neg09\n1 error\n");
        fixture("Neg09d.java",
                "\n\n\n\n\n\n\n\n\nclass Neg09d {\n\n    static class Nested<X> {}\n\n    void testQualified() {\n        Nested<?> m2 = new Neg09.Nested<>() {};\n    }\n}\n");
        checkCompile(true, "Neg09d.out", "Neg09d.java", "--release", "8", "-XDrawDiagnostics", "-Xlint:-options");
    }
}
