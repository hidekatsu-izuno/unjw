// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z12.java
class Compile04c4ab50ce0cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z12.out",
                "Z12.java:11:5: compiler.err.invalid.annotation.member.type\n1 error\n");
        fixture("Z12.java",
                "\n\n\n\n\n\n\n\n\n@interface An {\n    void a();\n}\n");
        checkCompile(true, "Z12.out", "-XDrawDiagnostics", "Z12.java");
    }
}
