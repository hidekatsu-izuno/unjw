// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/AccessNonStatic_neg.java
class Compileb1722c5eff89Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("AccessNonStatic_neg.out",
                "AccessNonStatic_neg.java:15:32: compiler.err.non-static.cant.be.ref: kindname.variable, this\nAccessNonStatic_neg.java:16:32: compiler.err.non-static.cant.be.ref: kindname.variable, n\nAccessNonStatic_neg.java:22:24: compiler.err.non-static.cant.be.ref: kindname.variable, this\nAccessNonStatic_neg.java:23:13: compiler.err.non-static.cant.be.ref: kindname.variable, n\n4 errors\n");
        fixture("AccessNonStatic_neg.java",
                "\n\n\n\n\n\n\n\npublic class AccessNonStatic_neg {\n\n    private int n = 0;\n\n    static {\n        ((Runnable) ()-> {\n            System.out.println(this);\n            System.out.println(n);\n        }).run();\n    }\n\n    public static void test() {\n        ((Runnable) ()-> {\n            Object o = this;\n            n++;\n        }).run();\n    }\n}\n");
        checkCompile(true, "AccessNonStatic_neg.out", "-XDrawDiagnostics", "AccessNonStatic_neg.java");
    }
}
