// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/8015505/T8015505.java
class Compile9748f3a8c7d4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/8015505");
        fixture("T8015505.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T8015505 {\n\n    <Z> List m() { return null; }\n\n    void test() {\n        List<?> l = m();\n    }\n}\n");
        checkCompile(false, null, "T8015505.java");
    }
}
