// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z4.java
class Compile85f91399b1a6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z4.out",
                "Z4.java:13:32: compiler.err.cant.resolve.location: kindname.variable, teal, , , (compiler.misc.location: kindname.class, Color, null)\n1 error\n");
        fixture("Z4.java",
                "\n\n\n\n\n\n\n\n\nenum Color { red, green, blue }\n\n@interface Colored {\n    Color value() default Color.teal;\n}\n");
        checkCompile(true, "Z4.out", "-XDrawDiagnostics", "Z4.java");
    }
}
