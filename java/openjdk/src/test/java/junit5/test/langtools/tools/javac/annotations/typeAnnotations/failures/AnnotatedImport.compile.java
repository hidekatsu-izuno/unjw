// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedImport.java
class Compile35f4bd57a1b8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedImport.out",
                "AnnotatedImport.java:10:13: compiler.err.expected: token.identifier\nAnnotatedImport.java:10:16: compiler.err.class.method.or.field.expected\nAnnotatedImport.java:11:1: compiler.err.class.method.or.field.expected\nAnnotatedImport.java:11:11: compiler.err.class.method.or.field.expected\nAnnotatedImport.java:12:1: compiler.err.class.method.or.field.expected\nAnnotatedImport.java:12:21: compiler.err.class.method.or.field.expected\n6 errors\n");
        fixture("AnnotatedImport.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\nimport java.@A util.List;\nimport @A java.util.Map;\nimport java.util.@A HashMap;\n\nclass AnnotatedImport { }\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "AnnotatedImport.out", "-XDrawDiagnostics", "AnnotatedImport.java");
    }
}
