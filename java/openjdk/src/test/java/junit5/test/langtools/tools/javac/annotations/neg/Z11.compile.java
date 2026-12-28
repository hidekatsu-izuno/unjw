// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z11.java
class Compilecd6e2e578134Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z11.out",
                "Z11.java:13:5: compiler.err.invalid.annotation.member.type\n1 error\n");
        fixture("Z11.java",
                "\n\n\n\n\n\n\n\n\nclass X {}\n\n@interface An {\n    X a();\n}\n");
        checkCompile(true, "Z11.out", "-XDrawDiagnostics", "Z11.java");
    }
}
