// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/speculative/MissingError.java
class Compile58bf267c55c6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/speculative");
        fixture("MissingError.out",
                "MissingError.java:16:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.String)\nMissingError.java:9:37: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer)\n2 errors\n");
        fixture("MissingError.java",
                "\n\n\n\n\n\nclass MissingError {\n    void test() {\n       mtest(new Bad(){ Integer i = \"\"; });\n    }\n\n    void mtest(Bad t){ }\n}\n\nclass Bad {\n    String s = 1;\n}\n");
        checkCompile(true, "MissingError.out", "-XDrawDiagnostics", "MissingError.java");
    }
}
