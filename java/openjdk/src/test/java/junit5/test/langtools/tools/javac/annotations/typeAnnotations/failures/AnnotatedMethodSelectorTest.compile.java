// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedMethodSelectorTest.java
class Compilec690f6a295f8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedMethodSelectorTest.out",
                "AnnotatedMethodSelectorTest.java:12:19: compiler.err.annotation.type.not.applicable.to.type: AnnotatedMethodSelectorTest.A\n1 error\n");
        fixture("AnnotatedMethodSelectorTest.java",
                "\n\n\n\n\n\n\n\nclass AnnotatedMethodSelectorTest {\n    @interface A {}\n    static public void main(String... args) {\n        java.util.@A Arrays.stream(args);\n    }\n}\n");
        checkCompile(true, "AnnotatedMethodSelectorTest.out", "-XDrawDiagnostics", "AnnotatedMethodSelectorTest.java");
    }
}
