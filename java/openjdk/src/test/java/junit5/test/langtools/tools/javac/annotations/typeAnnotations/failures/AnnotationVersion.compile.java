// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotationVersion.java
class Compilef7040df22f22Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotationVersion.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass myNumber<T extends @A Number> { }\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(false, null, "AnnotationVersion.java");
    }
}
