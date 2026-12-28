// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoDefaultAbstract.java
class Compile1766c30b7e5cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoDefaultAbstract.out",
                "NoDefaultAbstract.java:8:17: compiler.err.mod.not.allowed.here: default\n1 error\n");
        fixture("NoDefaultAbstract.java",
                "\n\n\n\n\n\n@interface NoDefaultAbstract {\n    default int m();\n}\n");
        checkCompile(true, "NoDefaultAbstract.out", "-XDrawDiagnostics", "NoDefaultAbstract.java");
    }
}
