// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/TyparamStaticScope2.java
class Compile720cb55eabd9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("TyparamStaticScope2.out",
                "TyparamStaticScope2.java:13:40: compiler.err.non-static.cant.be.ref: kindname.type.variable, T\n1 error\n");
        fixture("TyparamStaticScope2.java",
                "\n\n\n\n\n\n\n\n\npackage typaram.static_.scope2;\n\nclass JBug<T> {\n    static class Inner1 implements Set<T> {}\n}\n\ninterface Set<T> {}\n");
        checkCompile(true, "TyparamStaticScope2.out", "-XDrawDiagnostics", "TyparamStaticScope2.java");
    }
}
