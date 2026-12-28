// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedPackage2.java
class Compile406f2738eddaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedPackage2.out",
                "AnnotatedPackage2.java:9:8: compiler.err.expected: token.identifier\nAnnotatedPackage2.java:9:12: compiler.err.expected4: class, interface, enum, record\nAnnotatedPackage2.java:11:1: compiler.err.expected4: class, interface, enum, record\n3 errors\n");
        fixture("AnnotatedPackage2.java",
                "\n\n\n\n\n\n\n\npackage @A p1.p2;\n\nimport java.lang.annotation.*;\n\nclass AnnotatedPackage2 { }\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "AnnotatedPackage2.out", "-XDrawDiagnostics", "AnnotatedPackage2.java");
    }
}
