// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/BadTwrSyntax.java
class Compiled065e750a53eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("BadTwrSyntax.out",
                "BadTwrSyntax.java:13:43: compiler.err.illegal.start.of.expr\n1 error\n");
        fixture("BadTwrSyntax.java",
                "\n\n\n\n\n\n\n\nimport java.io.IOException;\npublic class BadTwrSyntax implements AutoCloseable {\n    public static void meth() {\n        // illegal double semicolon ending resources\n        try(BadTwr twrflow = new BadTwr();;) {\n            System.out.println(twrflow.toString());\n        }\n\n        // but one semicolon is fine\n        try(BadTwr twrflow = new BadTwr();) {\n            System.out.println(twrflow.toString());\n        }\n    }\n\n    public void close() {\n        ;\n    }\n}\n");
        checkCompile(true, "BadTwrSyntax.out", "-XDrawDiagnostics", "BadTwrSyntax.java");
    }
}
