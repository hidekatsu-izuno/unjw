// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/T8041704/ErrorMessageTest.java
class Compile3c5101b62f66Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/T8041704");
        fixture("ErrorMessageTest.out",
                "ErrorMessageTest.java:10:25: compiler.err.cant.resolve.location: kindname.class, MISSING, , , (compiler.misc.location: kindname.class, ErrorMessageTest, null)\n1 error\n");
        fixture("ErrorMessageTest.java",
                "\n\n\n\n\n\n\npublic class ErrorMessageTest {\n    void f(Runnable r) {\n        f(() -> { f(new MISSING() { public void run() {} }); });\n    }\n}\n");
        checkCompile(true, "ErrorMessageTest.out", "-XDrawDiagnostics", "ErrorMessageTest.java");
    }
}
