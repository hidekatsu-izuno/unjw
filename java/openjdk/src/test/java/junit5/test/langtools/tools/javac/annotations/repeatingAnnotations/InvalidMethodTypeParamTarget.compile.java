// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/InvalidMethodTypeParamTarget.java
class Compile4a22567143e7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("InvalidMethodTypeParamTarget.out",
                "InvalidMethodTypeParamTarget.java:19:13: compiler.err.invalid.repeatable.annotation.not.applicable: InvalidMethodTypeParamTarget.TC, <N>method()\n1 error\n");
        fixture("InvalidMethodTypeParamTarget.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass InvalidMethodTypeParamTarget {\n\n    @Target({ElementType.TYPE_PARAMETER, ElementType.METHOD})\n    @Repeatable(TC.class)\n    @interface T { int value(); }\n\n    @Target(ElementType.METHOD)\n    @interface TC { T[] value(); }\n\n    public <@T(1) @T(2) N> void method() { }\n}\n");
        checkCompile(true, "InvalidMethodTypeParamTarget.out", "-XDrawDiagnostics", "InvalidMethodTypeParamTarget.java");
    }
}
