// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/GenericThrowable.java
class Compile85ebd2d26e86Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("GenericThrowable.out",
                "GenericThrowable.java:10:35: compiler.err.generic.throwable\n1 error\n");
        fixture("GenericThrowable.java",
                "\n\n\n\n\n\n\n\n\nclass GenericThrowable<T> extends NullPointerException {\n}\n");
        checkCompile(true, "GenericThrowable.out", "-XDrawDiagnostics", "GenericThrowable.java");
    }
}
