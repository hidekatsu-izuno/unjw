// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedClassExpr.java
class Compile80458f2d43ddTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedClassExpr.out",
                "AnnotatedClassExpr.java:12:29: compiler.err.no.annotations.on.dot.class\nAnnotatedClassExpr.java:13:27: compiler.err.no.annotations.on.dot.class\nAnnotatedClassExpr.java:14:27: compiler.err.no.annotations.on.dot.class\nAnnotatedClassExpr.java:15:30: compiler.err.no.annotations.on.dot.class\nAnnotatedClassExpr.java:16:41: compiler.err.no.annotations.on.dot.class\nAnnotatedClassExpr.java:17:44: compiler.err.no.annotations.on.dot.class\nAnnotatedClassExpr.java:18:37: compiler.err.no.annotations.on.dot.class\n7 errors\n");
        fixture("AnnotatedClassExpr.java",
                "\n\n\n\n\n\nimport java.lang.annotation.*;\nimport java.util.List;\n\nclass AnnotatedClassExpr {\n  static void main() {\n    Object o1 = @A int.class;\n    o1 = @A int [] . class;\n    o1 = int @A [] . class;\n    o1 = int [] @A [] . class;\n    o1 = AnnotatedClassExpr @A [] .class;\n    o1 = @A AnnotatedClassExpr @A [] .class;\n    o1 = @A AnnotatedClassExpr.class;\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "AnnotatedClassExpr.out", "-XDrawDiagnostics", "AnnotatedClassExpr.java");
    }
}
