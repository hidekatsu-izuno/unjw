// OpenJDK 25 compiler fixture: test/langtools/tools/javac/QualifiedAccess/QualifiedAccess_4.java
class Compilefe0e99b811b0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/QualifiedAccess");
        fixture("QualifiedAccess_4.out",
                "QualifiedAccess_4.java:17:28: compiler.err.expected: '('\n1 error\n");
        fixture("QualifiedAccess_4.java",
                "\n\n\n\n\n\n\n\n\nimport pack1.P1;\n\nclass CMain {\n\n    class Foo {\n        class Bar {}\n    }\n    Foo.Bar yy  = x.new Foo.Bar();      // ERROR - Type in qualified 'new' must be unqualified\n}\n");
        checkCompile(true, "QualifiedAccess_4.out", "-XDrawDiagnostics", "QualifiedAccess_4.java");
    }
}
