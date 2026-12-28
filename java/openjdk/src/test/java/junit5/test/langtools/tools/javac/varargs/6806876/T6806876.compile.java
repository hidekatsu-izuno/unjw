// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/6806876/T6806876.java
class Compile0d088a9b09b5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/6806876");
        fixture("T6806876.out",
                "T6806876.java:11:32: compiler.warn.unchecked.generic.array.creation: java.lang.Number&java.lang.Comparable<? extends java.lang.Number&java.lang.Comparable<?>&java.lang.constant.Constable&java.lang.constant.ConstantDesc>&java.lang.constant.Constable&java.lang.constant.ConstantDesc[]\nT6806876.java:14:19: compiler.warn.unchecked.varargs.non.reifiable.type: T\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("T6806876.java",
                "\n\n\n\n\n\n\n\nclass T6806876 {\n    void test(Integer i, Long l) {\n        Comparable<?>[] res = m(i, l);\n    }\n\n    <T> T[] m(T...a) {\n        return null;\n    }\n}\n");
        checkCompile(true, "T6806876.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "T6806876.java");
    }
}
