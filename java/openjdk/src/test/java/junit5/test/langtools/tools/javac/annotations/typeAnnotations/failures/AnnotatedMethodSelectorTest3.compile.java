// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedMethodSelectorTest3.java
class Compiled33ce8a8dc9fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedMethodSelectorTest3.out",
                "AnnotatedMethodSelectorTest3.java:15:39: compiler.err.annotation.type.not.applicable.to.type: AnnotatedMethodSelectorTest3.A\n1 error\n");
        fixture("AnnotatedMethodSelectorTest3.java",
                "\n\n\n\n\n\n\n\nclass AnnotatedMethodSelectorTest3 {\n    @interface A {}\n    static <T> AnnotatedMethodSelectorTest3 id() {\n        return null;\n    }\n    static public void main(String... args) {\n        AnnotatedMethodSelectorTest3.<@A String> id().id().id().id().id();\n    }\n}\n");
        checkCompile(true, "AnnotatedMethodSelectorTest3.out", "-XDrawDiagnostics", "AnnotatedMethodSelectorTest3.java");
    }
}
