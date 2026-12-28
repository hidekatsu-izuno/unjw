// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeArgs/DuplicateAnnotationValue.java
class Compile832a4fb30fdeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeArgs");
        fixture("DuplicateAnnotationValue.out",
                "DuplicateAnnotationValue.java:10:42: compiler.err.duplicate.annotation.member.value: value, A\n1 error\n");
        fixture("DuplicateAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateAnnotationValue<K> {\n  DuplicateAnnotationValue<@A(value = 2, value = 1) String> l;\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { int value(); }\n");
        checkCompile(true, "DuplicateAnnotationValue.out", "-XDrawDiagnostics", "DuplicateAnnotationValue.java");
    }
}
