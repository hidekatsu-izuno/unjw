// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8194932/T8194932.java
class Compile6c0d8371e4fdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8194932");
        fixture("T8194932.out",
                "T8194932.java:11:12: compiler.err.ref.ambiguous: m, kindname.method, m(), Foo, kindname.method, m(), Foo\n1 error\n");
        fixture("T8194932.java",
                "\n\n\n\n\n\n\n\nclass T8194932 {\n    void test(Foo foo) {\n        foo.m(); //should get an ambiguity here\n    }\n}\n");
        checkCompile(true, "T8194932.out", "-XDrawDiagnostics", "T8194932.java");
    }
}
