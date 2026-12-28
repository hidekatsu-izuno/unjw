// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8030816/CrashLambdaExpressionWithNonAccessibleIdTest.java
class Compilef9510ae5d99dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8030816");
        fixture("CrashLambdaExpressionWithNonAccessibleIdTest.out",
                "CrashLambdaExpressionWithNonAccessibleIdTest.java:14:17: compiler.err.cant.resolve.location: kindname.class, A, , , (compiler.misc.location: kindname.class, CrashLambdaExpressionWithNonAccessibleIdTest, null)\n1 error\n");
        fixture("CrashLambdaExpressionWithNonAccessibleIdTest.java",
                "\n\n\n\n\n\n\n/* This test must make sure that javac won't crash when compiling lambda\n * containing an anonymous innerclass based on an unresolvable type.\n */\npublic class CrashLambdaExpressionWithNonAccessibleIdTest {\n    void m() {\n        m1(()-> {\n            new A(){\n                public void m11() {}\n            };\n        });\n\n    }\n\n    void m1(Runnable r) {}\n}\n");
        checkCompile(true, "CrashLambdaExpressionWithNonAccessibleIdTest.out", "-XDrawDiagnostics", "CrashLambdaExpressionWithNonAccessibleIdTest.java");
    }
}
