// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/EnumAsIdentifier.java
class Compiled3a11b4817aaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("EnumAsIdentifier.out",
                "EnumAsIdentifier.java:11:9: compiler.err.enum.as.identifier\n1 error\n");
        fixture("EnumAsIdentifier.java",
                "\n\n\n\n\n\n\n\npublic class EnumAsIdentifier {\n\n    int enum = 0;\n\n}\n\n");
        checkCompile(true, "EnumAsIdentifier.out", "-XDrawDiagnostics", "EnumAsIdentifier.java");
    }
}
