// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams/DuplicateAnnotationValue.java
class Compile7a3116e3bd71Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams");
        fixture("DuplicateAnnotationValue.out",
                "DuplicateAnnotationValue.java:11:31: compiler.err.duplicate.annotation.member.value: value, A\n1 error\n");
        fixture("DuplicateAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateAnnotationValue {\n  void method() {\n    class Inner<@A(value = 2, value = 1) K> {}\n  }\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { int value(); }\n");
        checkCompile(true, "DuplicateAnnotationValue.out", "-XDrawDiagnostics", "DuplicateAnnotationValue.java");
    }
}
