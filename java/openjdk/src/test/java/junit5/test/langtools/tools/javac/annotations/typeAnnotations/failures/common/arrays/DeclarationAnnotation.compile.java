// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays/DeclarationAnnotation.java
class Compile6ec587d64c8fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/arrays");
        fixture("DeclarationAnnotation.out",
                "DeclarationAnnotation.java:13:21: compiler.err.annotation.type.not.applicable.to.type: DA\nDeclarationAnnotation.java:10:21: compiler.err.annotation.type.not.applicable.to.type: DA\nDeclarationAnnotation.java:11:21: compiler.err.annotation.type.not.applicable.to.type: DA\nDeclarationAnnotation.java:12:21: compiler.err.annotation.type.not.applicable.to.type: DA\n4 errors\n");
        fixture("DeclarationAnnotation.java",
                "\n\n\n\n\n\n\n\nclass DeclarationAnnotation {\n    Object e1 = new @DA int[5];\n    Object e2 = new @DA String[42];\n    Object e3 = new @DA Object();\n    Object e4 = new @DA Object() { };\n}\n\n@interface DA { }\n");
        checkCompile(true, "DeclarationAnnotation.out", "-XDrawDiagnostics", "DeclarationAnnotation.java");
    }
}
