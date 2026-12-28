// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/static/StaticInvokeSimple.java
class Compile62a5be521232Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/static");
        fixture("StaticInvokeSimple.java",
                "\n\n\n\n\nimport java.util.stream.Stream;\n\nclass StaticInvokeSimple {\n    void test() {\n        Stream.empty();\n    }\n}\n");
        checkCompile(false, null, "-Xlint:-options", "StaticInvokeSimple.java");
    }
}
