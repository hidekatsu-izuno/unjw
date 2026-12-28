// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver/MissingAnnotationValue.java
class Compile45963fb359e9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver");
        fixture("MissingAnnotationValue.out",
                "MissingAnnotationValue.java:13:13: compiler.err.annotation.missing.default.value: A, field\n1 error\n");
        fixture("MissingAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\nimport static java.lang.annotation.RetentionPolicy.*;\nimport static java.lang.annotation.ElementType.*;\n\nclass MissingAnnotationValue {\n  void test(@A MissingAnnotationValue this) { }\n}\n\n@Target({TYPE_USE})\n@interface A { int field(); }\n");
        checkCompile(true, "MissingAnnotationValue.out", "-XDrawDiagnostics", "MissingAnnotationValue.java");
    }
}
