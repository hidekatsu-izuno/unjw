// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver/DuplicateTypeAnnotation.java
class Compilefb3a1184ecb9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver");
        fixture("DuplicateTypeAnnotation.out",
                "DuplicateTypeAnnotation.java:10:16: compiler.err.duplicate.annotation.missing.container: A\n1 error\n");
        fixture("DuplicateTypeAnnotation.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateTypeAnnotation {\n  void test(@A @A DuplicateTypeAnnotation this) { }\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { }\n");
        checkCompile(true, "DuplicateTypeAnnotation.out", "-XDrawDiagnostics", "DuplicateTypeAnnotation.java");
    }
}
