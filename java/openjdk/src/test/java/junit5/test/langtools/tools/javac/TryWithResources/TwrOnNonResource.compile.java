// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrOnNonResource.java
class Compilec0d2458018fdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrOnNonResource.out",
                "TwrOnNonResource.java:11:30: compiler.err.prob.found.req: (compiler.misc.try.not.applicable.to.type: (compiler.misc.inconvertible.types: TwrOnNonResource, java.lang.AutoCloseable))\nTwrOnNonResource.java:14:30: compiler.err.prob.found.req: (compiler.misc.try.not.applicable.to.type: (compiler.misc.inconvertible.types: TwrOnNonResource, java.lang.AutoCloseable))\nTwrOnNonResource.java:17:30: compiler.err.prob.found.req: (compiler.misc.try.not.applicable.to.type: (compiler.misc.inconvertible.types: TwrOnNonResource, java.lang.AutoCloseable))\n3 errors\n");
        fixture("TwrOnNonResource.java",
                "\n\n\n\n\n\n\n\nclass TwrOnNonResource {\n    public static void meth() {\n        try(TwrOnNonResource aonr = new TwrOnNonResource()) {\n            System.out.println(aonr.toString());\n        }\n        try(TwrOnNonResource aonr = new TwrOnNonResource()) {\n            System.out.println(aonr.toString());\n        } finally {;}\n        try(TwrOnNonResource aonr = new TwrOnNonResource()) {\n            System.out.println(aonr.toString());\n        } catch (Exception e) {;}\n    }\n\n    /*\n     * A close method, but the class is <em>not</em> Closeable or\n     * AutoCloseable.\n     */\n    public void close() {\n        throw new AssertionError(\"I'm not Closable!\");\n    }\n}\n");
        checkCompile(true, "TwrOnNonResource.out", "-XDrawDiagnostics", "TwrOnNonResource.java");
    }
}
