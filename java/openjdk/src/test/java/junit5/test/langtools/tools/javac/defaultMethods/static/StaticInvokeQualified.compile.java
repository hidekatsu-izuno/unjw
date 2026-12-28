// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/static/StaticInvokeQualified.java
class Compile1890ab3745cfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/static");
        fixture("StaticInvokeQualified.java",
                "\n\n\n\n\n\nclass StaticInvokeQualified {\n    void test() {\n        java.util.stream.Stream.empty();\n    }\n}\n");
        checkCompile(false, null, "-Xlint:-options", "StaticInvokeQualified.java");
    }
}
