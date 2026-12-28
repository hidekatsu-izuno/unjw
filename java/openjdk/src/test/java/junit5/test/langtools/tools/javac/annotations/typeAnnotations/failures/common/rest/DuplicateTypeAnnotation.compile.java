// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/rest/DuplicateTypeAnnotation.java
class Compilea1c40c259d36Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/rest");
        fixture("DuplicateTypeAnnotation.out",
                "DuplicateTypeAnnotation.java:11:12: compiler.err.duplicate.annotation.missing.container: A\n1 error\n");
        fixture("DuplicateTypeAnnotation.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateTypeAnnotation {\n  void test() {\n    new @A @A String();\n  }\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { }\n");
        checkCompile(true, "DuplicateTypeAnnotation.out", "-XDrawDiagnostics", "DuplicateTypeAnnotation.java");
    }
}
