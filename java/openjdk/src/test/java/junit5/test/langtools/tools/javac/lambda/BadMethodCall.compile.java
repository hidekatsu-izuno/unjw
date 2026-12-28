// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadMethodCall.java
class Compile80e60c684e41Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadMethodCall.out",
                "BadMethodCall.java:15:50: compiler.err.cant.apply.symbol: kindname.method, id, java.util.List<I>, java.lang.String, kindname.class, BadMethodCall, (compiler.misc.infer.no.conforming.assignment.exists: I, (compiler.misc.inconvertible.types: java.lang.String, java.util.List<I>))\n1 error\n");
        fixture("BadMethodCall.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass BadMethodCall {\n    <I> List<I> id(List<I> z) { return null; };\n\n    List<String> cons(String s, List<String> ls) { return null; }\n\n    void test(List<Object> lo) { Object t = cons(id(\"\"),lo); }\n}\n");
        checkCompile(true, "BadMethodCall.out", "-XDrawDiagnostics", "BadMethodCall.java");
    }
}
