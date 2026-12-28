// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays/MissingAnnotationValue.java
class Compilee07111097232Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays");
        fixture("MissingAnnotationValue.out",
                "MissingAnnotationValue.java:12:12: compiler.err.annotation.missing.default.value: A, field\n1 error\n");
        fixture("MissingAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass MissingAnnotationValue {\n  void test() {\n    String @A [] s;\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { int field(); }\n");
        checkCompile(true, "MissingAnnotationValue.out", "-XDrawDiagnostics", "MissingAnnotationValue.java");
    }
}
