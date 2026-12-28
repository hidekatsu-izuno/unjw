// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/parambounds/MissingAnnotationValue.java
class Compile3fcfd1c4853eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/parambounds");
        fixture("MissingAnnotationValue.out",
                "MissingAnnotationValue.java:10:40: compiler.err.annotation.missing.default.value: A, field\n1 error\n");
        fixture("MissingAnnotationValue.java",
                "import java.lang.annotation.*;\n\n\n\n\n\n\n\n\nclass MissingAnnotationValue<K extends @A Object> {\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { int field(); }\n");
        checkCompile(true, "MissingAnnotationValue.out", "-XDrawDiagnostics", "MissingAnnotationValue.java");
    }
}
