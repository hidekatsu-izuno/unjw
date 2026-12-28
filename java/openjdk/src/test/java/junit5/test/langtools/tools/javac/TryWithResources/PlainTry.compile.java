// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/PlainTry.java
class Compilef1a98189cd8cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("PlainTry.out",
                "PlainTry.java:10:9: compiler.err.try.without.catch.finally.or.resource.decls\n1 error\n");
        fixture("PlainTry.java",
                "\n\n\n\n\n\n\npublic class PlainTry {\n    public static void meth() {\n        try {\n            ;\n        }\n    }\n}\n");
        checkCompile(true, "PlainTry.out", "-XDrawDiagnostics", "PlainTry.java");
    }
}
