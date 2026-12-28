// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams/MissingAnnotationValue.java
class Compile30ddf8456a0bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/innertypeparams");
        fixture("MissingAnnotationValue.out",
                "MissingAnnotationValue.java:12:17: compiler.err.annotation.missing.default.value: A, field\n1 error\n");
        fixture("MissingAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass MissingAnnotationValue {\n  void innermethod() {\n    class Inner<@A K> { }\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { int field(); }\n");
        checkCompile(true, "MissingAnnotationValue.out", "-XDrawDiagnostics", "MissingAnnotationValue.java");
    }
}
