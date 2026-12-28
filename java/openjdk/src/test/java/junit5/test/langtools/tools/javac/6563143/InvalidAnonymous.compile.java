// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6563143/InvalidAnonymous.java
class Compile5637d5186ffdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6563143");
        fixture("InvalidAnonymous.out",
                "InvalidAnonymous.java:10:13: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.class, InvalidAnonymous, null)\n1 error\n");
        fixture("InvalidAnonymous.java",
                "\n\n\n\n\n\n\npublic class InvalidAnonymous {\n    private void t() {\n        new Undefined() {};\n    }\n}\n");
        checkCompile(true, "InvalidAnonymous.out", "-XDrawDiagnostics", "InvalidAnonymous.java");
        checkCompile(true, "InvalidAnonymous.out", "-XDrawDiagnostics", "-Xlint:overrides", "InvalidAnonymous.java");
    }
}
