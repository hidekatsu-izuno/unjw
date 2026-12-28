// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T7090499.java
class Compilef5b456a84b97Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T7090499.out",
                "T7090499.java:11:13: compiler.warn.raw.class.use: T7090499, T7090499<X>\n1 warning\n");
        fixture("T7090499.java",
                "\n\n\n\n\n\n\nclass T7090499<X> {\n    {\n        new Object() {\n            T7090499 x;\n        };\n    }\n}\n");
        checkCompile(false, "T7090499.out", "-Xlint:rawtypes", "-XDrawDiagnostics", "T7090499.java");
    }
}
