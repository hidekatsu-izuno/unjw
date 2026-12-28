// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadMethodCall2.java
class Compilee7118e1ec0c5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadMethodCall2.out",
                "BadMethodCall2.java:9:13: compiler.err.cant.resolve.location.args: kindname.method, nonExistent, , @26, (compiler.misc.location.1: kindname.variable, rec, java.lang.Object)\nBadMethodCall2.java:10:13: compiler.err.cant.resolve.location.args: kindname.method, nonExistent, , @26, (compiler.misc.location.1: kindname.variable, rec, java.lang.Object)\nBadMethodCall2.java:11:13: compiler.err.cant.resolve.location.args: kindname.method, nonExistent, , @31, (compiler.misc.location.1: kindname.variable, rec, java.lang.Object)\n3 errors\n");
        fixture("BadMethodCall2.java",
                "\n\n\n\n\n\nclass BadMethodCall2 {\n     void test(Object rec) {\n         rec.nonExistent(System.out::println);\n         rec.nonExistent(()->{});\n         rec.nonExistent(true ? \"1\" : \"2\");\n     }\n}\n");
        checkCompile(true, "BadMethodCall2.out", "-XDrawDiagnostics", "BadMethodCall2.java");
    }
}
