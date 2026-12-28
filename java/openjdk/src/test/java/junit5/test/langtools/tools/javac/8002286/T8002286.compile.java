// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8002286/T8002286.java
class Compiled06257299a92Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8002286");
        fixture("T8002286.out",
                "T8002286.java:8:22: compiler.err.cant.resolve.location.args: kindname.method, value, , , (compiler.misc.location: kindname.annotation, T8002286.Anno, null)\n1 error\n");
        fixture("T8002286.java",
                "\n\n\n\n\n\nclass T8002286 {\n    @Anno(nonExistent())\n    static class Test { }\n\n    @interface Anno { }\n}\n");
        checkCompile(true, "T8002286.out", "-XDrawDiagnostics", "T8002286.java");
    }
}
