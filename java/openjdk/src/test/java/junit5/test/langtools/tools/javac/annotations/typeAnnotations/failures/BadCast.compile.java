// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/BadCast.java
class Compile1140ca4bae3fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("BadCast.out",
                "BadCast.java:12:19: compiler.err.illegal.start.of.type\n1 error\n");
        fixture("BadCast.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass BadCast {\n  static void main() {\n    Object o = (@A) \"\";\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "BadCast.out", "-XDrawDiagnostics", "BadCast.java");
    }
}
