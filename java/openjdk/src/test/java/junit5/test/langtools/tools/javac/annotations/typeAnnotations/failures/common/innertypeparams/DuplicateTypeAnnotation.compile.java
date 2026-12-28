// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams/DuplicateTypeAnnotation.java
class Compilebc970af58240Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams");
        fixture("DuplicateTypeAnnotation.out",
                "DuplicateTypeAnnotation.java:11:20: compiler.err.duplicate.annotation.missing.container: A\n1 error\n");
        fixture("DuplicateTypeAnnotation.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass DuplicateTypeAnno {\n  void innermethod() {\n    class Inner<@A @A K> { }\n  }\n}\n\n@Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n@interface A { }\n");
        checkCompile(true, "DuplicateTypeAnnotation.out", "-XDrawDiagnostics", "DuplicateTypeAnnotation.java");
    }
}
