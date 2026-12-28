// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg08.java
class Compile27e3ff58a652Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg08.out",
                "Neg08.java:13:27: compiler.err.cant.apply.diamond.1: java.lang.String, (compiler.misc.diamond.non.generic: java.lang.String)\n1 error\n");
        fixture("Neg08.java",
                "\n\n\n\n\n\n\n\n\n\nclass Neg08 {\n   public static void meth() {\n     String s = new String<>(\"foo\");\n   }\n}\n");
        checkCompile(true, "Neg08.out", "Neg08.java", "-XDrawDiagnostics");
    }
}
