// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/7097436/T7097436.java
class Compile2fa624dcb4f5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/7097436");
        fixture("T7097436.out",
                "T7097436.java:13:20: compiler.warn.varargs.unsafe.use.varargs.param: ls\nT7097436.java:14:25: compiler.warn.varargs.unsafe.use.varargs.param: ls\nT7097436.java:15:20: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.util.List<java.lang.String>[], java.lang.String)\nT7097436.java:16:26: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.util.List<java.lang.String>[], java.lang.Integer[])\n2 errors\n2 warnings\n");
        fixture("T7097436.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass T7097436 {\n    @SafeVarargs\n    static void m(List<String>... ls) {\n        Object o = ls; //warning\n        Object[] oArr = ls; //warning\n        String s = ls; // no warning\n        Integer[] iArr = ls; // no warning\n    }\n}\n");
        checkCompile(true, "T7097436.out", "-Xlint:varargs", "-Werror", "-XDrawDiagnostics", "T7097436.java");
    }
}
