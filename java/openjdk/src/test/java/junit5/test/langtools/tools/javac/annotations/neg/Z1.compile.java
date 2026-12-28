// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z1.java
class Compile8f5e0dfdd634Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z1.out",
                "Z1.java:16:10: compiler.err.cant.resolve: kindname.variable, teal, , \n1 error\n");
        fixture("Z1.java",
                "\n\n\n\n\n\n\n\n\nenum Color { red, green, blue }\n\n@interface Colored {\n    Color value();\n}\n\n@Colored(teal)\nclass Martian {\n}\n");
        checkCompile(true, "Z1.out", "-XDrawDiagnostics", "Z1.java");
    }
}
