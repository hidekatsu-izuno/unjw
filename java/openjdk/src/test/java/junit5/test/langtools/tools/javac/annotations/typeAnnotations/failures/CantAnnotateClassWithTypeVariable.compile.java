// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/CantAnnotateClassWithTypeVariable.java
class Compile322d02c80942Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("CantAnnotateClassWithTypeVariable.out",
                "CantAnnotateClassWithTypeVariable.java:18:14: compiler.err.type.annotation.inadmissible: (compiler.misc.type.annotation.1: @CantAnnotateClassWithTypeVariable.TA), CantAnnotateClassWithTypeVariable.A, @CantAnnotateClassWithTypeVariable.TA CantAnnotateClassWithTypeVariable.A.B<T>\n1 error\n");
        fixture("CantAnnotateClassWithTypeVariable.java",
                "\n\n\n\n\n\nimport java.lang.annotation.ElementType;\nimport java.lang.annotation.Target;\n\npublic class CantAnnotateClassWithTypeVariable {\n  @Target(ElementType.TYPE_USE)\n  @interface TA {}\n\n  static class A {\n    static class B<T> {}\n  }\n\n  <T> @TA A.B<T> f() {}\n}\n");
        checkCompile(true, "CantAnnotateClassWithTypeVariable.out", "-XDrawDiagnostics", "CantAnnotateClassWithTypeVariable.java");
    }
}
