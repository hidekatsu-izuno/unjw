// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/private/Private07.java
class Compile1bb92e1f9a33Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/private");
        fixture("Private07.out",
                "Private07.java:9:20: compiler.err.mod.not.allowed.here: private\n1 error\n");
        fixture("Private07.java",
                "\n\n\n\n\n\n\n@interface Private07 {\n    private String name();\n}\n");
        checkCompile(true, "Private07.out", "-XDrawDiagnostics", "Private07.java");
    }
}
