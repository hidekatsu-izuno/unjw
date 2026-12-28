// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/AnnotatedMethodSelectorTest2.java
class Compile71090a509468Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("AnnotatedMethodSelectorTest2.out",
                "AnnotatedMethodSelectorTest2.java:12:42: compiler.err.annotation.type.not.applicable.to.type: AnnotatedMethodSelectorTest2.A\nAnnotatedMethodSelectorTest2.java:13:23: compiler.err.annotation.type.not.applicable.to.type: AnnotatedMethodSelectorTest2.A\n2 errors\n");
        fixture("AnnotatedMethodSelectorTest2.java",
                "\n\n\n\n\n\n\nclass AnnotatedMethodSelectorTest2<T> {\n    @interface A {}\n    class Inner {}\n    static public void main(String... args) {\n        new AnnotatedMethodSelectorTest2<@A String>() {\n            java.util.@A List l;\n        }.hashCode();\n    }\n}\n");
        checkCompile(true, "AnnotatedMethodSelectorTest2.out", "-XDrawDiagnostics", "AnnotatedMethodSelectorTest2.java");
    }
}
