// OpenJDK 25 compiler fixture: test/langtools/tools/javac/conditional/Conditional.java
class Compile8103ddd15fbdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/conditional");
        fixture("Conditional.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass Conditional {\n    void test() {\n        String[] sa = null;\n        List<String> ls = sa == null ? Arrays.asList(sa) :\n            Collections.emptyList();\n    }\n}\n");
        checkCompile(false, null, "Conditional.java");
    }
}
