// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadAccess02.java
class Compilebe054d78c8edTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadAccess02.out",
                "BadAccess02.java:21:52: compiler.err.cant.ref.non.effectively.final.var: j, (compiler.misc.lambda)\nBadAccess02.java:29:56: compiler.err.cant.ref.non.effectively.final.var: j, (compiler.misc.lambda)\n2 errors\n");
        fixture("BadAccess02.java",
                "\n\n\n\n\n\n\n\n\npublic class BadAccess02 {\n\n    interface SAM {\n        int m(int h);\n    }\n\n    static void test1() {\n        int l = 0; //effectively final\n        int j = 0; //non-effectively final\n        j = 2;\n        final int L = 0;\n        SAM s = (int h) -> { int k = 0; return h + j + l + L; };\n    }\n\n    void test2() {\n        int l = 0; //effectively final\n        int j = 0; //non-effectively final\n        j = 2;\n        final int L = 0;\n        SAM s = (int h) -> { int k = 0; return h + k + j + l + L; };\n    }\n}\n");
        checkCompile(true, "BadAccess02.out", "-XDrawDiagnostics", "BadAccess02.java");
    }
}
