// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/WrongTarget2.java
class Compile8968b0390531Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("WrongTarget2.out",
                "WrongTarget2.java:12:6: compiler.err.annotation.type.not.applicable\n1 error\n");
        fixture("WrongTarget2.java",
                "\n\n\n\n\n\n\n\n\nimport java.lang.annotation.Inherited;\nclass Field {{\n     @Inherited int vec;\n}}\n");
        checkCompile(true, "WrongTarget2.out", "-XDrawDiagnostics", "WrongTarget2.java");
    }
}
