// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/ImplicitFinal.java
class Compile1648ef491f51Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("ImplicitFinal.out",
                "ImplicitFinal.java:14:13: compiler.err.try.resource.may.not.be.assigned: r\nImplicitFinal.java:20:13: compiler.err.try.resource.may.not.be.assigned: r1\nImplicitFinal.java:26:13: compiler.err.try.resource.may.not.be.assigned: r2\nImplicitFinal.java:32:13: compiler.err.try.resource.may.not.be.assigned: r3\n4 errors\n");
        fixture("ImplicitFinal.java",
                "\n\n\n\n\n\n\n\nimport java.io.IOException;\n\nclass ImplicitFinal implements AutoCloseable {\n    public static void meth() {\n        try(ImplicitFinal r = new ImplicitFinal()) {\n            r = null; //disallowed\n        } catch (IOException ioe) { // Not reachable\n            throw new AssertionError(\"Shouldn't reach here\", ioe);\n        }\n\n        try(@SuppressWarnings(\"unchecked\") ImplicitFinal r1 = new ImplicitFinal()) {\n            r1 = null; //disallowed\n        } catch (IOException ioe) { // Not reachable\n            throw new AssertionError(\"Shouldn't reach here\", ioe);\n        }\n\n        try(final ImplicitFinal r2 = new ImplicitFinal()) {\n            r2 = null; //disallowed\n        } catch (IOException ioe) { // Not reachable\n            throw new AssertionError(\"Shouldn't reach here\", ioe);\n        }\n\n        try(final @SuppressWarnings(\"unchecked\") ImplicitFinal r3 = new ImplicitFinal()) {\n            r3 = null; //disallowed\n        } catch (IOException ioe) { // Not reachable\n            throw new AssertionError(\"Shouldn't reach here\", ioe);\n        }\n    }\n    public void close() throws IOException {\n        throw new IOException();\n    }\n}\n");
        checkCompile(true, "ImplicitFinal.out", "-XDrawDiagnostics", "ImplicitFinal.java");
    }
}
