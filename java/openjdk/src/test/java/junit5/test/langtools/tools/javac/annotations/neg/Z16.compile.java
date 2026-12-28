// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z16.java
class Compilea25744e973a0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z16.out",
                "Z16.java:13:27: compiler.err.cant.resolve.location: kindname.variable, redx, , , (compiler.misc.location: kindname.annotation, Colored, null)\n1 error\n");
        fixture("Z16.java",
                "\n\n\n\n\n\n\n\n\nenum Color { red, green, blue }\n\n@interface Colored {\n    Color value() default redx;\n}\n");
        checkCompile(true, "Z16.out", "-XDrawDiagnostics", "Z16.java");
    }
}
