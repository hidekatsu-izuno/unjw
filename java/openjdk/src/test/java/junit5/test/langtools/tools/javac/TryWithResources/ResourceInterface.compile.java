// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/ResourceInterface.java
class Compilee6e223115234Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("ResourceInterface.out",
                "ResourceInterface.java:15:23: compiler.err.unreported.exception.implicit.close: ResourceInterface.E1, r2\n1 error\n");
        fixture("ResourceInterface.java",
                "\n\n\n\n\n\n\n\nclass ResourceInterface {\n    public void test1() {\n        try(Resource1 r1 = null) { }\n    }\n\n    public void test2() {\n        try(Resource2 r2 = null) { }\n    }\n\n    static class E1 extends Exception {}\n\n    static class E2 extends Exception {}\n\n\n    interface C1 extends AutoCloseable {\n       void close() throws E1;\n    }\n\n    interface C2 extends AutoCloseable {\n       void close() throws E2;\n    }\n\n    interface C3 extends AutoCloseable {\n       void close() throws E2, E1;\n    }\n\n    static interface Resource1 extends C1, C2 {}\n\n    static interface Resource2 extends C1, C3 {}\n}\n");
        checkCompile(true, "ResourceInterface.out", "-XDrawDiagnostics", "ResourceInterface.java");
    }
}
