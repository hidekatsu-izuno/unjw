// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ImportUnnamed/Dummy.java
class Compilef736e2cf790fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/ImportUnnamed");
        fixture("Dummy.out",
                "A.java:3:13: compiler.err.expected: '.'\n1 error\n");
        fixture("foo/A.java",
                "/* /nodynamiccopyright/ */\n\nimport Dummy;\n\nclass A {\n    Dummy x = null;\n}\n");
        checkCompile(true, "Dummy.out", "-XDrawDiagnostics", "foo/A.java");
    }
}
