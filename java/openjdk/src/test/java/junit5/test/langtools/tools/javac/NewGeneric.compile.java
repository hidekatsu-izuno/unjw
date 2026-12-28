// OpenJDK 25 compiler fixture: test/langtools/tools/javac/NewGeneric.java
class Compilea1c404efb75dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("NewGeneric.out",
                "NewGeneric.java:13:28: compiler.err.type.found.req: (compiler.misc.type.parameter: T), (compiler.misc.type.req.class)\n1 error\n");
        fixture("NewGeneric.java",
                "\n\n\n\n\n\n\n\n\n\npublic class NewGeneric {\n    private static class Type<T> {\n        Type() { T t = new T(); }\n    }\n}\n");
        checkCompile(true, "NewGeneric.out", "-XDrawDiagnostics", "NewGeneric.java");
    }
}
