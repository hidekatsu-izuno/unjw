// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg17.java
class Compile5c18e94922baTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg17.out",
                "Neg17.java:19:21: compiler.err.cant.resolve.location.args: kindname.method, n, , , (compiler.misc.location: kindname.class, Neg17<java.lang.Object>, null)\n1 error\n");
        fixture("Neg17.java",
                "\n\n\n\n\n\n\nimport java.util.Collections;\n\nabstract class Neg17<T> {\n\n   abstract void m();\n\n   void meth() {\n       Collections.singletonList(new Neg17<>() { void m() {} }).get(0).m(); // good.\n       Collections.singletonList(new Neg17<>() {\n                 void m() {}\n                 private void n() {}\n           }).get(0).n(); // bad unknown method n()\n   }\n}\n");
        checkCompile(true, "Neg17.out", "Neg17.java", "-XDrawDiagnostics");
    }
}
