// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/5086027/T5086027.java
class Compile19476b89e382Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/5086027");
        fixture("T5086027.out",
                "T5086027.java:10:21: compiler.err.generic.throwable\n1 error\n");
        fixture("T5086027.java",
                "\n\n\n\n\n\n\n\npublic class T5086027<T> {\n    class X extends Exception {}\n}\n");
        checkCompile(true, "T5086027.out", "-XDrawDiagnostics", "T5086027.java");
    }
}
