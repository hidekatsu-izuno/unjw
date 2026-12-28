// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/StaticMethodNegTest.java
class Compile295036153c3cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("StaticMethodNegTest.out",
                "StaticMethodNegTest.java:23:12: compiler.err.not.encl.class: A\n1 error\n");
        fixture("StaticMethodNegTest.java",
                "\n\n\n\n\n\n\n\ninterface A {\n  static String m() {\n    return \"A\";\n  }\n}\n\ninterface B {\n  static String m() {\n    return \"B\";\n  }\n}\n\ninterface AB extends A, B {\n static String m() {\n   return A.super.m();\n }\n}\n\n");
        checkCompile(true, "StaticMethodNegTest.out", "-XDrawDiagnostics", "StaticMethodNegTest.java");
    }
}
