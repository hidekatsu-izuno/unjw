// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/ErroneousParameters.java
class Compile84deadd4b602Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser");
        fixture("ErroneousParameters.out",
                "ErroneousParameters.java:10:36: compiler.err.varargs.must.be.last\nErroneousParameters.java:11:39: compiler.err.expected3: ',', ')', '['\nErroneousParameters.java:12:40: compiler.err.illegal.start.of.type\nErroneousParameters.java:13:41: compiler.err.expected: ']'\nErroneousParameters.java:14:38: compiler.err.expected3: ',', ')', '['\n5 errors\n");
        fixture("ErroneousParameters.java",
                "\n\n\n\n\n\n\npublic class ErroneousParameters {\n\n    public static void test(int... extraVarArg, int additionalParam) { }\n    public static void test(byte param...) { }\n    public static void test(char param,) { }\n    public static void test(short param[) { }\n    public static void test(int param=) { }\n\n}\n");
        checkCompile(true, "ErroneousParameters.out", "-XDrawDiagnostics", "ErroneousParameters.java");
    }
}
