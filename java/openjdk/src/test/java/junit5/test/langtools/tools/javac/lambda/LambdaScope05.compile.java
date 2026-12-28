// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/LambdaScope05.java
class Compile0bf06420ba6bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("LambdaScope05.out",
                "LambdaScope05.java:13:47: compiler.err.already.defined.in.clinit: kindname.variable, p, kindname.static.init, kindname.class, LambdaScope05\nLambdaScope05.java:14:40: compiler.err.already.defined: kindname.variable, p, kindname.constructor, LambdaScope05()\nLambdaScope05.java:17:43: compiler.err.already.defined.in.clinit: kindname.variable, p, kindname.static.init, kindname.class, LambdaScope05\nLambdaScope05.java:21:43: compiler.err.already.defined.in.clinit: kindname.variable, p, kindname.instance.init, kindname.class, LambdaScope05\nLambdaScope05.java:25:43: compiler.err.already.defined: kindname.variable, p, kindname.method, m_static()\nLambdaScope05.java:29:43: compiler.err.already.defined: kindname.variable, p, kindname.method, m()\n6 errors\n");
        fixture("LambdaScope05.java",
                "\n\n\n\n\n\n\nclass LambdaScope05 {\n    interface VoidFun1 {\n        void m(int i);\n    }\n\n    static Runnable r1 = () -> { VoidFun1 p = p -> { }; };\n    Runnable r2 = () -> { VoidFun1 p = p -> { }; };\n\n    static {\n        Runnable r = () -> { VoidFun1 p = p -> { }; };\n    }\n\n    {\n        Runnable r = () -> { VoidFun1 p = p -> { }; };\n    }\n\n    static void m_static() {\n        Runnable r = () -> { VoidFun1 p = p -> { }; };\n    }\n\n    void m() {\n        Runnable r = () -> { VoidFun1 p = p -> { }; };\n    }\n}\n");
        checkCompile(true, "LambdaScope05.out", "-XDrawDiagnostics", "LambdaScope05.java");
    }
}
