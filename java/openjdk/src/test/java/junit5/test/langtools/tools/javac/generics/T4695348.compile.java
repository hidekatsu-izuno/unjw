// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/T4695348.java
class Compilef274365945beTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("T4695348.out",
                "T4695348.java:11:12: compiler.err.non-static.cant.be.ref: kindname.type.variable, T\n1 error\n");
        fixture("T4695348.java",
                "\n\n\n\n\n\n\n\n\nclass T4695348<T> {\n    static T x = null;\n}\n");
        checkCompile(true, "T4695348.out", "-XDrawDiagnostics", "T4695348.java");
    }
}
