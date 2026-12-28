// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/CyclicAnnotation.java
class Compilead84bc5beff2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("CyclicAnnotation.out",
                "CyclicAnnotation.java:13:11: compiler.err.cyclic.annotation.element: Baz\n1 error\n");
        fixture("CyclicAnnotation.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Repeatable(Foo.class)\n@interface Baz {\n    Foo[] value() default {};\n}\n\n@Repeatable(Baz.class)\n@interface Foo{\n    Baz[] value() default {};\n}\n\n@Foo(value = {@Baz,@Baz})\n@Baz(value = {@Foo,@Foo})\npublic class CyclicAnnotation {}\n");
        checkCompile(true, "CyclicAnnotation.out", "-XDrawDiagnostics", "CyclicAnnotation.java");
    }
}
