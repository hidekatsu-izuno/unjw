// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference32.java
class Compile204b752e31edTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference32.out",
                "MethodReference32.java:17:45: compiler.warn.unchecked.varargs.non.reifiable.type: java.util.List<java.lang.Integer>\nMethodReference32.java:18:40: compiler.warn.unchecked.varargs.non.reifiable.type: java.util.List<java.lang.Integer>\nMethodReference32.java:20:14: compiler.warn.unchecked.generic.array.creation: java.util.List<java.lang.Integer>[]\nMethodReference32.java:21:14: compiler.warn.unchecked.generic.array.creation: java.util.List<java.lang.Integer>[]\n- compiler.err.warnings.and.werror\n1 error\n4 warnings\n");
        fixture("MethodReference32.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass MethodReference32 {\n\n    interface SAM {\n        MethodReference32 m(List<Integer> l1, List<Integer> l2);\n    }\n\n    MethodReference32 meth(List<Integer>... lli) { return null; }\n    MethodReference32(List<Integer>... lli) { }\n\n    SAM s1 = this::meth;\n    SAM s2 = MethodReference32::new;\n}\n");
        checkCompile(true, "MethodReference32.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "MethodReference32.java");
    }
}
