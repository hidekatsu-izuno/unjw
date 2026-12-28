// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference52.java
class Compile7b3c55aaf62dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference52.out",
                "MethodReference52.java:35:25: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: int[], long[]))\nMethodReference52.java:37:28: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.mref: (compiler.misc.inconvertible.types: java.lang.Class<? extends java.util.List>, java.lang.Class<java.util.List<java.lang.String>>))\n2 errors\n");
        fixture("MethodReference52.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass MethodReference52 {\n\n    interface Clone1 {\n        int[] m();\n    }\n\n    interface Clone2 {\n        Object m();\n    }\n\n    interface WrongClone {\n        long[] m();\n    }\n\n    interface GetClass {\n        Class<? extends List> m();\n    }\n\n    interface WrongGetClass {\n        Class<List<String>> m();\n    }\n\n    void test(int[] iarr, List<String> ls) {\n        Clone1 c1 = iarr::clone; //ok\n        Clone2 c2 = iarr::clone; //ok - type more generic\n        WrongClone c3 = iarr::clone; //bad return type\n        GetClass c4 = ls::getClass; //ok\n        WrongGetClass c5 = ls::getClass; //bad return type\n    }\n}\n");
        checkCompile(true, "MethodReference52.out", "-XDrawDiagnostics", "MethodReference52.java");
    }
}
