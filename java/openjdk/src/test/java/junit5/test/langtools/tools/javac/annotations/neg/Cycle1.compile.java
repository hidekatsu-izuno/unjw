// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Cycle1.java
class Compilec9f364169f3dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Cycle1.out",
                "Cycle1.java:13:9: compiler.err.cyclic.annotation.element: cycle1.Foo\n1 error\n");
        fixture("Cycle1.java",
                "\n\n\n\n\n\n\n\n\npackage cycle1;\n\n@interface Foo {\n    Foo foo();\n}\n");
        checkCompile(true, "Cycle1.out", "-XDrawDiagnostics", "Cycle1.java");
    }
}
