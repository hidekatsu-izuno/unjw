// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/wildcards/DuplicateAnnotationValue.java
class Compile69fb22262d68Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/wildcards");
        fixture("DuplicateAnnotationValue.out",
                "DuplicateAnnotationValue.java:10:42: compiler.err.duplicate.annotation.member.value: value, A\n1 error\n");
        fixture("DuplicateAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateAnnotationValue<K> {\n  DuplicateAnnotationValue<@A(value = 2, value = 1) ?> l;\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { int value(); }\n");
        checkCompile(true, "DuplicateAnnotationValue.out", "-XDrawDiagnostics", "DuplicateAnnotationValue.java");
    }
}
