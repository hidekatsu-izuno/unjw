// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Digits.java
class Compiledafb768f8985Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("Digits.out",
                "Digits.java:11:43: compiler.err.illegal.nonascii.digit\n1 error\n");
        fixture("Digits.java",
                "\n\n\n\n\n\n\nclass Digits\n{\n    public static final double good =  1.23;\n    public static final double bad  =  1.2\\u0663;\n}\n");
        checkCompile(true, "Digits.out", "-XDrawDiagnostics", "Digits.java");
    }
}
