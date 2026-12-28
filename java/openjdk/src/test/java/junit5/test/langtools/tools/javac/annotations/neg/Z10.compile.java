// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Z10.java
class Compile60e53fb29bf4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Z10.out",
                "Z10.java:11:8: compiler.err.invalid.annotation.member.type\n1 error\n");
        fixture("Z10.java",
                "\n\n\n\n\n\n\n\n\n@interface An {\n    int[][] a();\n }\n");
        checkCompile(true, "Z10.out", "-XDrawDiagnostics", "Z10.java");
    }
}
