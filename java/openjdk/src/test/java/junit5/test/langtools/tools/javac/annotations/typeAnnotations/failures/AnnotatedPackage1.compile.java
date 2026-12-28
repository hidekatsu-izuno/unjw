// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedPackage1.java
class Compiled92a91120549Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedPackage1.out",
                "AnnotatedPackage1.java:9:14: compiler.err.expected: token.identifier\nAnnotatedPackage1.java:9:17: compiler.err.expected4: class, interface, enum, record\nAnnotatedPackage1.java:11:1: compiler.err.expected4: class, interface, enum, record\n3 errors\n");
        fixture("AnnotatedPackage1.java",
                "\n\n\n\n\n\n\n\npackage name.@A p1.p2;\n\nimport java.lang.annotation.*;\n\nclass AnnotatedPackage1 { }\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "AnnotatedPackage1.out", "-XDrawDiagnostics", "AnnotatedPackage1.java");
    }
}
