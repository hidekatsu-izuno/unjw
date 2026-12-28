// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/7126754/T7126754.java
class Compilee5cf0d06a86cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/7126754");
        fixture("T7126754.out",
                "T7126754.java:13:68: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.util.List<compiler.misc.type.captureof: 1, ? extends java.util.List<? extends java.lang.String>>, java.util.List<java.util.List<? extends java.lang.String>>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T7126754.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T7126754 {\n    List<? extends List<? extends String>> c = null;\n    List<List<? extends String>> d = (List<List<? extends String>>)c;\n}\n");
        checkCompile(true, "T7126754.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "T7126754.java");
    }
}
