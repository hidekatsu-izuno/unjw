// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/AbstractClass_neg.java
class Compile29c7d4f9cf72Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("AbstractClass_neg.out",
                "AbstractClass_neg.java:16:17: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: AbstractClass_neg.SAM)\n1 error\n");
        fixture("AbstractClass_neg.java",
                "\n\n\n\n\n\n\n\npublic class AbstractClass_neg {\n\n    abstract class SAM {\n        abstract int m();\n    }\n\n    void test() {\n        SAM s = ()-> 6;\n    }\n}\n");
        checkCompile(true, "AbstractClass_neg.out", "-XDrawDiagnostics", "AbstractClass_neg.java");
    }
}
