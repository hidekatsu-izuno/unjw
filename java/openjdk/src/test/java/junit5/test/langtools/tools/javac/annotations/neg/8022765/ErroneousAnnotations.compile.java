// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/8022765/ErroneousAnnotations.java
class Compile2232720e8e9fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg/8022765");
        fixture("ErroneousAnnotations.out",
                "ErroneousAnnotations.java:24:9: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.annotation, ErroneousAnnotations.Annot, null)\nErroneousAnnotations.java:8:6: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.class, ErroneousAnnotations, null)\nErroneousAnnotations.java:10:6: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.annotation.Annotation)\nErroneousAnnotations.java:12:13: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.class, ErroneousAnnotations, null)\nErroneousAnnotations.java:16:16: compiler.err.annotation.not.valid.for.type: int\nErroneousAnnotations.java:16:17: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.class, ErroneousAnnotations, null)\nErroneousAnnotations.java:18:16: compiler.err.annotation.not.valid.for.type: int\nErroneousAnnotations.java:20:21: compiler.err.not.annotation.type: ErroneousAnnotations.PrimitiveImpl\n8 errors\n");
        fixture("ErroneousAnnotations.java",
                "\n\n\n\n\n\nclass ErroneousAnnotations {\n    @Undefined //no \"is not an annotation type error\"\n    private int f1;\n    @String //produce \"is not an annotation type error\"\n    private int f2;\n    @Annot(@Undefined)\n    private int f3;\n    @Annot(@String)\n    private int f4;\n    @Primitive(@Undefined)\n    private int f5;\n    @Primitive(@String)\n    private int f6;\n    @PrimitiveWrap(@PrimitiveImpl)\n    private int f7;\n\n    @interface Annot {\n        Undefined value();\n    }\n\n    @interface PrimitiveWrap {\n        Primitive value();\n    }\n\n    @interface Primitive {\n        int value();\n    }\n\n    interface PrimitiveImpl extends Primitive {\n    }\n}\n\n");
        checkCompile(true, "ErroneousAnnotations.out", "-XDrawDiagnostics", "ErroneousAnnotations.java");
    }
}
