// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference54.java
class Compile304131226096Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference54.out",
                "MethodReference54.java:15:9: compiler.err.cant.resolve.location: kindname.variable, nonExistent, , , (compiler.misc.location: kindname.class, MethodReference54, null)\n1 error\n");
        fixture("MethodReference54.java",
                "\n\n\n\n\n\n\nclass MethodReference54 {\n\n    interface SAM {\n        void m();\n    }\n\n    void test() {\n        nonExistent.m(MethodReference54::get);\n    }\n\n    static String get() { return \"\"; }\n}\n");
        checkCompile(true, "MethodReference54.out", "-XDrawDiagnostics", "MethodReference54.java");
    }
}
