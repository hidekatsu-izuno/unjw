// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ExtendArray.java
class Compile26ba6fdcd4a5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ExtendArray.out",
                "ExtendArray.java:11:40: compiler.err.type.found.req: java.lang.Object[], (compiler.misc.type.req.class)\n1 error\n");
        fixture("ExtendArray.java",
                "\n\n\n\n\n\n\n\n// Note that an error is expected, but not a crash.\n\npublic class ExtendArray extends Object[] {}\n");
        checkCompile(true, "ExtendArray.out", "-XDrawDiagnostics", "ExtendArray.java");
    }
}
