// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/InvalidExpression3.java
class Compileaf311cb6551aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("InvalidExpression3.out",
                "InvalidExpression3.java:14:71: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: java.lang.String, int))\n1 error\n");
        fixture("InvalidExpression3.java",
                "\n\n\n\n\n\n\n\nimport java.util.Comparator;\n\npublic class InvalidExpression3 {\n\n    void test() {\n        Comparator<Integer> c2 = (Integer i1, Integer i2) -> { return \"0\"; }; //return type need to match\n    }\n}\n");
        checkCompile(true, "InvalidExpression3.out", "-XDrawDiagnostics", "InvalidExpression3.java");
    }
}
