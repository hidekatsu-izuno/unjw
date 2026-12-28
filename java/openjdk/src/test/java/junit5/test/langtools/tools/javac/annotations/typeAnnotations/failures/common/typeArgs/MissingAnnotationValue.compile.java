// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeArgs/MissingAnnotationValue.java
class Compile59b5a41831e8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/typeArgs");
        fixture("MissingAnnotationValue.out",
                "MissingAnnotationValue.java:11:26: compiler.err.annotation.missing.default.value: A, field\n1 error\n");
        fixture("MissingAnnotationValue.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass MissingAnnotationValue<K> {\n  MissingAnnotationValue<@A String> l;\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { int field(); }\n");
        checkCompile(true, "MissingAnnotationValue.out", "-XDrawDiagnostics", "MissingAnnotationValue.java");
    }
}
