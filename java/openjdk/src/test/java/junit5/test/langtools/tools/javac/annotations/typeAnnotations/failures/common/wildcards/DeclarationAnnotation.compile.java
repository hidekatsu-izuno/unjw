// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/wildcards/DeclarationAnnotation.java
class Compilec0ab188abd49Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/wildcards");
        fixture("DeclarationAnnotation.out",
                "DeclarationAnnotation.java:15:10: compiler.err.annotation.type.not.applicable.to.type: DA\n1 error\n");
        fixture("DeclarationAnnotation.java",
                "\n\n\n\n\n\n\n\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Target;\nimport java.util.List;\n\nclass DeclarationAnnotation {\n    List<@DA ? extends Object> bad;\n    List<@TA ? extends Object> good;\n}\n\n@interface DA { }\n\n@Target(ElementType.TYPE_USE)\n@interface TA { }\n");
        checkCompile(true, "DeclarationAnnotation.out", "-XDrawDiagnostics", "DeclarationAnnotation.java");
    }
}
