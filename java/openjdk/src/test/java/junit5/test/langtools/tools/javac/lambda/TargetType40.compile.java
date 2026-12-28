// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType40.java
class Compile6baa8b9d1c48Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType40.out",
                "TargetType40.java:16:21: compiler.err.void.not.allowed.here\n1 error\n");
        fixture("TargetType40.java",
                "\n\n\n\n\n\n\n\nclass TargetType40 {\n    void m(String s) { }\n    void m(Integer i) { }\n\n    void void_method() {}\n\n    void test() {\n       m(void_method());\n    }\n}\n");
        checkCompile(true, "TargetType40.out", "-XDrawDiagnostics", "TargetType40.java");
    }
}
