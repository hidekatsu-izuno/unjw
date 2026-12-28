// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/T8057794.java
class Compile560ecdb66e21Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("T8057794.out",
                "T8057794.java:10:29: compiler.err.type.var.cant.be.deref\n1 error\n");
        fixture("T8057794.java",
                "\n\n\n\n\n\n\nclass T8057794<T> {\n    void t() {\n        System.out.println(T.class.getSimpleName());\n    }\n}\n");
        checkCompile(true, "T8057794.out", "-XDrawDiagnostics", "T8057794.java");
    }
}
