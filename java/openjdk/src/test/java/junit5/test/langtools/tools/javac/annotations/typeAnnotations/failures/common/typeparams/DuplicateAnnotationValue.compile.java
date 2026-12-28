// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeparams/DuplicateAnnotationValue.java
class Compilec84a6334ab91Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeparams");
        fixture("DuplicateAnnotationValue.out",
                "DuplicateAnnotationValue.java:9:46: compiler.err.duplicate.annotation.member.value: value, A\n1 error\n");
        fixture("DuplicateAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateAnnotationValue<@A(value = 2, value = 1) K> {\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { int value(); }\n");
        checkCompile(true, "DuplicateAnnotationValue.out", "-XDrawDiagnostics", "DuplicateAnnotationValue.java");
    }
}
