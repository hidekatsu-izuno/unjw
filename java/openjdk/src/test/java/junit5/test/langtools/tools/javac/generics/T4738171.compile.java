// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/T4738171.java
class Compile30927c325b85Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("T4738171.out",
                "T4738171.java:11:14: compiler.err.non-static.cant.be.ref: kindname.type.variable, T\n1 error\n");
        fixture("T4738171.java",
                "\n\n\n\n\n\n\n\n\ninterface If<T> {\n    final If<T> C0 = null;\n}\n");
        checkCompile(true, "T4738171.out", "-XDrawDiagnostics", "T4738171.java");
    }
}
