// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType57.java
class Compile72e454326777Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType57.out",
                "TargetType57.java:14:42: compiler.err.cant.resolve.location.args: kindname.method, nonExistentMethod, , , (compiler.misc.location.1: kindname.variable, s, java.lang.Integer)\n1 error\n");
        fixture("TargetType57.java",
                "\n\n\n\n\n\n\nimport java.util.*;\nimport java.util.function.*;\n\nclass TargetType57 {\n\n    void test(List<Integer> list) {\n        m(list, s -> s.intValue(), s -> s.nonExistentMethod());\n    }\n\n    <U, R, S_IN, S_OUT> R m(List<S_IN> list,\n                        Function<S_IN, S_OUT> f1,\n                        Function<S_OUT, R> f2) { return null; }\n}\n");
        checkCompile(true, "TargetType57.out", "-XDrawDiagnostics", "TargetType57.java");
    }
}
