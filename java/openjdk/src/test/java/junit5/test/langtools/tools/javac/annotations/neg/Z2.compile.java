// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z2.java
class Compile4f2d58f98109Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z2.out",
                "Z2.java:13:11: compiler.err.default.allowed.in.intf.annotation.member\n1 error\n");
        fixture("Z2.java",
                "\n\n\n\n\n\n\n\n\nenum Color { red, green, blue }\n\ninterface Colored {\n    Color value() default Color.red;\n}\n");
        checkCompile(true, "Z2.out", "-XDrawDiagnostics", "Z2.java");
    }
}
