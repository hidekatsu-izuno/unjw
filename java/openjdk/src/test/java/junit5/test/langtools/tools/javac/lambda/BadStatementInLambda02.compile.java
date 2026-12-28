// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadStatementInLambda02.java
class Compilef20647cde0ddTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadStatementInLambda02.out",
                "BadStatementInLambda02.java:16:42: compiler.err.cant.resolve.location: kindname.class, NonExistentClass, , , (compiler.misc.location: kindname.class, BadStatementInLambda02, null)\n1 error\n");
        fixture("BadStatementInLambda02.java",
                "\n\n\n\n\n\n\n\n\nclass BadStatementInLambda02 {\n\n    interface SAM {\n        void m();\n    }\n\n    { call(()-> { System.out.println(new NonExistentClass() + \"\"); }); }\n\n    void call(SAM s) { }\n}\n");
        checkCompile(true, "BadStatementInLambda02.out", "-XDrawDiagnostics", "BadStatementInLambda02.java");
    }
}
