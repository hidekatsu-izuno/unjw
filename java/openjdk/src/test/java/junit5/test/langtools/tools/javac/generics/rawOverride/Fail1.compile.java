// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rawOverride/Fail1.java
class Compile9d8c6edba71cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rawOverride");
        fixture("Fail1.out",
                "Fail1.java:21:1: compiler.err.does.not.override.abstract: C, f(MyList), A\n1 error\n");
        fixture("Fail1.java",
                "\n\n\n\n\n\n\n\n\n\ninterface MyList<T> {}\n\ninterface A {\n    void f(MyList l);\n}\n\nclass B {\n    public void f(MyList<String> l) { }\n}\n\nclass C extends B implements A { }\n");
        checkCompile(true, "Fail1.out", "-XDrawDiagnostics", "Fail1.java");
    }
}
