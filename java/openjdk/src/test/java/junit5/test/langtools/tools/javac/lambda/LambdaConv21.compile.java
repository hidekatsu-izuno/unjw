// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaConv21.java
class Compile5006e5c6f87bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaConv21.out",
                "LambdaConv21.java:25:43: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: void, java.lang.Void))\nLambdaConv21.java:32:33: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.missing.ret.val: java.lang.Void))\nLambdaConv21.java:33:53: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.unexpected.ret.val))\nLambdaConv21.java:36:33: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.missing.ret.val: java.lang.Void))\n4 errors\n");
        fixture("LambdaConv21.java",
                "\n\n\n\n\n\n\n\nclass LambdaConv21 {\n\n    interface SAM_void<X> {\n        void m();\n    }\n\n    interface SAM_java_lang_Void {\n        Void m();\n    }\n\n    static void m_void() { }\n\n    static Void m_java_lang_Void() { return null; }\n\n    static void testExpressionLambda() {\n        SAM_void s1 = ()->m_void(); //ok\n        SAM_java_lang_Void s2 = ()->m_void(); //no - incompatible target\n        SAM_void s3 = ()->m_java_lang_Void(); //ok - expression statement lambda is compatible with void\n        SAM_java_lang_Void s4 = ()->m_java_lang_Void(); //ok\n    }\n\n    static void testStatementLambda() {\n        SAM_void s1 = ()-> { m_void(); }; //ok\n        SAM_java_lang_Void s2 = ()-> { m_void(); }; //no - missing return value\n        SAM_void s3 = ()-> { return m_java_lang_Void(); }; //no - unexpected return value\n        SAM_java_lang_Void s4 = ()-> { return m_java_lang_Void(); }; //ok\n        SAM_void s5 = ()-> { m_java_lang_Void(); }; //ok\n        SAM_java_lang_Void s6 = ()-> { m_java_lang_Void(); }; //no - missing return value\n    }\n}\n");
        checkCompile(true, "LambdaConv21.out", "-XDrawDiagnostics", "LambdaConv21.java");
    }
}
