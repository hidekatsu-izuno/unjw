// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver/DeclarationAnnotation.java
class Compilec05aebfa177eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver");
        fixture("DeclarationAnnotation.out",
                "DeclarationAnnotation.java:14:14: compiler.err.annotation.type.not.applicable.to.type: DA\n1 error\n");
        fixture("DeclarationAnnotation.java",
                "\n\n\n\n\n\n\n\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Target;\n\nclass DeclarationAnnotation {\n    void bad(@DA DeclarationAnnotation this) {}\n    void good(@TA DeclarationAnnotation this) {}\n}\n\n@interface DA { }\n\n@Target(ElementType.TYPE_USE)\n@interface TA { }\n");
        checkCompile(true, "DeclarationAnnotation.out", "-XDrawDiagnostics", "DeclarationAnnotation.java");
    }
}
