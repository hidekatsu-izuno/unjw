// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoStaticAbstract.java
class Compile0b832891564aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoStaticAbstract.out",
                "NoStaticAbstract.java:9:16: compiler.err.mod.not.allowed.here: static\n1 error\n");
        fixture("NoStaticAbstract.java",
                "\n\n\n\n\n\n\n@interface NoStaticAbstract {\n    static int m();\n}\n");
        checkCompile(true, "NoStaticAbstract.out", "-XDrawDiagnostics", "NoStaticAbstract.java");
    }
}
