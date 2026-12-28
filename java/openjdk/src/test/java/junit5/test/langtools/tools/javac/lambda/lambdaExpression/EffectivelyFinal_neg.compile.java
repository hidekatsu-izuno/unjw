// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/lambdaExpression/EffectivelyFinal_neg.java
class Compile60dd48733c07Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/lambdaExpression");
        fixture("EffectivelyFinal_neg.out",
                "EffectivelyFinal_neg.java:17:17: compiler.err.cant.ref.non.effectively.final.var: s2, (compiler.misc.lambda)\nEffectivelyFinal_neg.java:18:36: compiler.err.cant.ref.non.effectively.final.var: n, (compiler.misc.lambda)\nEffectivelyFinal_neg.java:19:36: compiler.err.cant.ref.non.effectively.final.var: s, (compiler.misc.lambda)\nEffectivelyFinal_neg.java:20:17: compiler.err.cant.ref.non.effectively.final.var: s, (compiler.misc.lambda)\n4 errors\n");
        fixture("EffectivelyFinal_neg.java",
                "\n\n\n\n\n\n\n\npublic class EffectivelyFinal_neg {\n\n    void test() {\n        String s = \"a\";\n        String s2 = \"a\";\n        int n = 1;\n        ((Runnable)\n            ()-> {\n                s2 = \"b\"; //re-assign illegal here\n                System.out.println(n);\n                System.out.println(s);\n                s = \"b\"; // not effectively final\n            }\n        ).run();\n        n = 2; // not effectively final\n    }\n}\n");
        checkCompile(true, "EffectivelyFinal_neg.out", "-XDrawDiagnostics", "EffectivelyFinal_neg.java");
    }
}
