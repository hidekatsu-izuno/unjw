// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/7157165/T7157165.java
class Compile336e81d83173Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser/7157165");
        fixture("T7157165.out",
                "T7157165.java:11:20: compiler.err.expected2: >, ','\nT7157165.java:11:22: compiler.err.expected: token.identifier\nT7157165.java:11:28: compiler.err.expected: token.identifier\n3 errors\n");
        fixture("T7157165.java",
                "\n\n\n\n\n\n\n\n\nclass T7157165 {\n    Foo<? extends A|B> foo1 = null;\n}\n");
        checkCompile(true, "T7157165.out", "-XDrawDiagnostics", "T7157165.java");
    }
}
