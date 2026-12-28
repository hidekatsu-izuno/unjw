// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadAccess.java
class Compile23ab01f4c942Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadAccess.out",
                "BadAccess.java:22:22: compiler.err.non-static.cant.be.ref: kindname.variable, i\n1 error\n");
        fixture("BadAccess.java",
                "\n\n\n\n\n\n\n\n\npublic class BadAccess {\n\n    int i;\n    static int I;\n\n    interface SAM {\n        int m();\n    }\n\n    static void test1() {\n        int l = 0; //effectively final\n        final int L = 0;\n        SAM s = ()-> i + I + l + L;\n    }\n\n    void test2() {\n        int l = 0; //effectively final\n        final int L = 0;\n        SAM s = ()-> i + I + l + L;\n    }\n}\n");
        checkCompile(true, "BadAccess.out", "-XDrawDiagnostics", "BadAccess.java");
    }
}
