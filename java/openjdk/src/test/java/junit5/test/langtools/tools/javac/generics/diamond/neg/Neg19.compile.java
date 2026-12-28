// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg19.java
class Compile33b208afdcbeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg19.out",
                "Neg19.java:13:34: compiler.err.report.access: Neg19_01.Private, private, Neg19_01\n1 error\n");
        fixture("Neg19.java",
                "\n\n\n\n\n\n\n\n\nclass Neg19 {\n    public static void meth() {\n        new Neg19_01<Neg19>().foo(new Neg19_01<>()); // OK.\n        new Neg19_01<Neg19>().foo(new Neg19_01<>() {}); // ERROR.\n    }\n}\n\nclass Neg19_01<T> {\n    private class Private {}\n    Neg19_01() {}\n    void foo(Neg19_01<Private> p) {}\n}\n");
        checkCompile(true, "Neg19.out", "Neg19.java", "-XDrawDiagnostics");
    }
}
