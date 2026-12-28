// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ExprQualifiedType.java
class Compilec4007ba8926fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ExprQualifiedType.out",
                "ExprQualifiedType.java:18:9: compiler.err.unexpected.type: kindname.class,kindname.package, kindname.value\nExprQualifiedType.java:19:9: compiler.err.unexpected.type: kindname.class,kindname.package, kindname.value\n2 errors\n");
        fixture("ExprQualifiedType.java",
                "\n\n\n\n\n\n\n\n\npublic class ExprQualifiedType {\n\n    static class Nested {\n        static int i;\n        static void m() { i = 1; }\n    }\n\n    static void test() {\n        new ExprQualifiedType().Nested.i = 1;\n        new ExprQualifiedType().Nested.m();\n    }\n}\n");
        checkCompile(true, "ExprQualifiedType.out", "-XDrawDiagnostics", "ExprQualifiedType.java");
    }
}
