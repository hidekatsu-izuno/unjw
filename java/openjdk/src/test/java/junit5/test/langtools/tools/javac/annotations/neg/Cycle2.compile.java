// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Cycle2.java
class Compiled5d2217e7b45Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Cycle2.out",
                "Cycle2.java:13:9: compiler.err.cyclic.annotation.element: cycle2.Bar\n1 error\n");
        fixture("Cycle2.java",
                "\n\n\n\n\n\n\n\n\npackage cycle2;\n\n@interface Bar {\n    Baz baz();\n}\n\n@interface Baz {\n    Bar bar();\n}\n");
        checkCompile(true, "Cycle2.out", "-XDrawDiagnostics", "Cycle2.java");
    }
}
