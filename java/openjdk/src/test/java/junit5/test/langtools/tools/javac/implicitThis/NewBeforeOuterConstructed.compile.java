// OpenJDK 25 compiler fixture: test/langtools/tools/javac/implicitThis/NewBeforeOuterConstructed.java
class Compile1ea0e5afaaccTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/implicitThis");
        fixture("NewBeforeOuterConstructed.out",
                "NewBeforeOuterConstructed.java:27:21: compiler.err.cant.ref.before.ctor.called: this\n1 error\n");
        fixture("NewBeforeOuterConstructed.java",
                "\n\n\n\n\n\n\n\nimport java.io.*;\n\npublic class NewBeforeOuterConstructed extends PrintStream {\n      private class NullOutputStream extends OutputStream {\n              public NullOutputStream() {\n                      super();\n              }\n              public void write(int b) { }\n              public void write(byte b[]) { }\n              public void write(byte b[], int off, int len) { }\n              public void flush() { }\n              public void close() { }\n      }\n       public NewBeforeOuterConstructed() {\n                // The 'new' below is illegal, as the outer\n                // constructor has not been called when the\n                // implicit reference to 'this' is evaluated\n                // during the new instance expression.\n              super(new NullOutputStream());\n      }\n}\n");
        checkCompile(true, "NewBeforeOuterConstructed.out", "-XDrawDiagnostics", "NewBeforeOuterConstructed.java");
    }
}
