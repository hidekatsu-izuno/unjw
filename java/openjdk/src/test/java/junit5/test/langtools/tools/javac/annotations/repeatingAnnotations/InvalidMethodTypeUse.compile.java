// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/InvalidMethodTypeUse.java
class Compile29078f71e870Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("InvalidMethodTypeUse.out",
                "InvalidMethodTypeUse.java:20:15: compiler.err.invalid.repeatable.annotation.not.applicable.in.context: InvalidMethodTypeUse.TC\n1 error\n");
        fixture("InvalidMethodTypeUse.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass InvalidMethodTypeUse {\n\n    @Target({ElementType.TYPE_USE, ElementType.METHOD, ElementType.TYPE_PARAMETER})\n    @Repeatable(TC.class)\n    @interface T { int value(); }\n\n    @Target({ElementType.METHOD, ElementType.TYPE_PARAMETER})\n    @interface TC { T[] value(); }\n\n    void method() {\n        this.<@T(1) @T(2) String>method2();\n    }\n\n    <@T(3) S> void method2() { }\n}\n");
        checkCompile(true, "InvalidMethodTypeUse.out", "-XDrawDiagnostics", "InvalidMethodTypeUse.java");
    }
}
