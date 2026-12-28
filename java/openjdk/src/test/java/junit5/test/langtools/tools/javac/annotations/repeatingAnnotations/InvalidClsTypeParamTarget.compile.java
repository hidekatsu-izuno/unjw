// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/InvalidClsTypeParamTarget.java
class Compilee551dea095dbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("InvalidClsTypeParamTarget.out",
                "InvalidClsTypeParamTarget.java:19:16: compiler.err.invalid.repeatable.annotation.not.applicable: InvalidClsTypeParamTarget.TC, InvalidClsTypeParamTarget.Test\n1 error\n");
        fixture("InvalidClsTypeParamTarget.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass InvalidClsTypeParamTarget {\n\n    @Target({ElementType.TYPE_PARAMETER, ElementType.TYPE_USE, ElementType.FIELD})\n    @Repeatable(TC.class)\n    @interface T { int value(); }\n\n    @Target(ElementType.FIELD)\n    @interface TC { T[] value(); }\n\n    class Test<@T(1) @T(2) N> {\n    }\n}\n");
        checkCompile(true, "InvalidClsTypeParamTarget.out", "-XDrawDiagnostics", "InvalidClsTypeParamTarget.java");
    }
}
