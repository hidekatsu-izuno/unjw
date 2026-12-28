// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/StaticFields.java
class Compilebdfd13b63c94Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("StaticFields.out",
                "StaticFields.java:14:11: compiler.err.expected: token.identifier\nStaticFields.java:17:17: compiler.err.illegal.start.of.expr\nStaticFields.java:19:33: compiler.err.illegal.start.of.expr\nStaticFields.java:22:19: compiler.err.illegal.start.of.expr\n4 errors");
        fixture("StaticFields.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass C {\n  static int f;\n  // static block\n  static {\n    @A C.f = 1;\n  }\n  // static ref\n  int a = @A C.f;\n  // static method\n  static int f() { return @A C.f; }\n  // main\n  public static void meth() {\n    int a = @A C.f;\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "StaticFields.out", "-XDrawDiagnostics", "StaticFields.java");
    }
}
