// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays/DuplicateTypeAnnotation.java
class Compilea6b8201ed7b1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays");
        fixture("DuplicateTypeAnnotation.out",
                "DuplicateTypeAnnotation.java:11:15: compiler.err.duplicate.annotation.missing.container: A\n1 error\n");
        fixture("DuplicateTypeAnnotation.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateTypeAnnotation {\n  void test() {\n    String @A @A [] s;\n  }\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { }\n");
        checkCompile(true, "DuplicateTypeAnnotation.out", "-XDrawDiagnostics", "DuplicateTypeAnnotation.java");
    }
}
