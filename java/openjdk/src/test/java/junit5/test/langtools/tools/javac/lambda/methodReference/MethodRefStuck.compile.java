// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodRefStuck.java
class Compileac4e9da3c022Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodRefStuck.out",
                "MethodRefStuck.java:15:18: compiler.err.cant.apply.symbol: kindname.constructor, I, boolean, java.util.Optional<java.lang.Boolean>, kindname.class, MethodRefStuck.I, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.infer.no.conforming.instance.exists: U, java.util.Optional<U>, boolean))\n1 error\n");
        fixture("MethodRefStuck.java",
                "\n\n\n\n\n\n\nimport java.util.Optional;\nimport java.util.stream.Stream;\n\npublic abstract class MethodRefStuck {\n  public static void main(Stream<String> xs, Optional<String> x) {\n    xs.map(\n        c -> {\n          return new I(x.map(c::equals));\n        });\n  }\n\n  static class I {\n    I(boolean i) {}\n  }\n}\n");
        checkCompile(true, "MethodRefStuck.out", "-XDrawDiagnostics", "MethodRefStuck.java");
    }
}
