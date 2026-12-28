// OpenJDK 25 compiler fixture: test/langtools/tools/javac/meth/VarargsWarn.java
class Compile49f3a85b7102Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/meth");
        fixture("VarargsWarn.out",
                "VarargsWarn.java:15:32: compiler.warn.inexact.non-varargs.call: java.lang.Object, java.lang.Object[]\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("VarargsWarn.java",
                "\n\n\n\n\n\n\n\nimport java.lang.invoke.*;\n\nclass VarargsWarn {\n    void test(MethodHandle mh) throws Throwable {\n        mh.invokeExact((Integer[])null);\n        mh.invoke((Integer[])null);\n        mh.invokeWithArguments((Integer[])null); //not a sig poly method - warning here!\n    }\n}\n");
        checkCompile(true, "VarargsWarn.out", "-XDrawDiagnostics", "-Werror", "VarargsWarn.java");
    }
}
