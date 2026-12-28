// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrFlow.java
class Compilebc2d788bbf9cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrFlow.out",
                "TwrFlow.java:14:11: compiler.err.except.never.thrown.in.try: java.io.IOException\nTwrFlow.java:12:21: compiler.err.unreported.exception.implicit.close: CustomCloseException, twrFlow\n2 errors\n");
        fixture("TwrFlow.java",
                "\n\n\n\n\n\n\n\nimport java.io.IOException;\npublic class TwrFlow implements AutoCloseable {\n    public static void meth() {\n        try(TwrFlow twrFlow = new TwrFlow()) {\n            System.out.println(twrFlow.toString());\n        } catch (IOException ioe) { // Not reachable\n            throw new AssertionError(\"Shouldn't reach here\", ioe);\n        }\n        // CustomCloseException should be caught or added to throws clause\n    }\n\n    /*\n     * A close method, but the class is <em>not</em> Closeable or\n     * AutoCloseable.\n     */\n    public void close() throws CustomCloseException {\n        throw new CustomCloseException();\n    }\n}\n\nclass CustomCloseException extends Exception {}\n");
        checkCompile(true, "TwrFlow.out", "-XDrawDiagnostics", "TwrFlow.java");
    }
}
