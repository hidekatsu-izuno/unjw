// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4906100.java
class Compile52f32c6d589aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T4906100.out",
                "T4906100.java:10:20: compiler.warn.empty.if\n1 warning\n");
        fixture("T4906100.java",
                "\n\n\n\n\n\n\nclass T4906100 {\n    void f1(int a, int b) {\n        if (a == b);\n            System.out.println(\"a == b\");\n    }\n\n    @SuppressWarnings(\"empty\")\n    void f2(int a, int b) {\n        if (a == b);\n            System.out.println(\"a == b\");\n    }\n\n    // check that { } is not treated as an empty statement\n    void f3(int a, int b) {\n        if (a == b) { }\n            System.out.println(\"a == b\");\n    }\n}\n");
        checkCompile(false, "T4906100.out", "-XDrawDiagnostics", "-Xlint:empty", "T4906100.java");
    }
}
