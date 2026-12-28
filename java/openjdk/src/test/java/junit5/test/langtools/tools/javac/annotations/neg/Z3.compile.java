// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z3.java
class Compileb4e4d3cf11c4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z3.out",
                "Z3.java:13:11: compiler.err.default.allowed.in.intf.annotation.member\n1 error\n");
        fixture("Z3.java",
                "\n\n\n\n\n\n\n\n\nenum Color { red, green, blue }\n\nclass Colored {\n    Color value() default Color.red;\n}\n");
        checkCompile(true, "Z3.out", "-XDrawDiagnostics", "Z3.java");
    }
}
