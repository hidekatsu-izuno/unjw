// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/TyparamLit.java
class Compilea7d4cbc4221fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("TyparamLit.out",
                "TyparamLit.java:11:16: compiler.err.type.var.cant.be.deref\n1 error\n");
        fixture("TyparamLit.java",
                "\n\n\n\n\n\n\n\n\nclass TyparamLit<T> {\n    Class x = T.class;\n}\n");
        checkCompile(true, "TyparamLit.out", "-XDrawDiagnostics", "TyparamLit.java");
    }
}
