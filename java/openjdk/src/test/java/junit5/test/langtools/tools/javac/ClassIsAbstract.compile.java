// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ClassIsAbstract.java
class Compileabf460d63293Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ClassIsAbstract.out",
                "ClassIsAbstract.java:16:9: compiler.err.abstract.cant.be.instantiated: Abs\n1 error\n");
        fixture("ClassIsAbstract.java",
                "\n\n\n\n\n\n\n\n\n\nabstract class Abs {\n}\n\nclass ClassIsAbstract {\n    void method() {\n        new Abs();\n    }\n}\n");
        checkCompile(true, "ClassIsAbstract.out", "-XDrawDiagnostics", "ClassIsAbstract.java");
    }
}
