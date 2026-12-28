// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/InvalidRepAnnoOnCast.java
class Compile0ceaa8e49b7fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("InvalidRepAnnoOnCast.out",
                "InvalidRepAnnoOnCast.java:19:17: compiler.err.invalid.repeatable.annotation.not.applicable.in.context: InvalidRepAnnoOnCast.TC\n1 error\n");
        fixture("InvalidRepAnnoOnCast.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass InvalidRepAnnoOnCast {\n\n    @Target({ElementType.TYPE_USE, ElementType.TYPE_PARAMETER})\n    @Repeatable(TC.class)\n    @interface T { int value(); }\n\n    @Target(ElementType.TYPE_PARAMETER)\n    @interface TC { T[] value(); }\n\n    String s = (@T(1) @T(2) String) new Object();\n}\n");
        checkCompile(true, "InvalidRepAnnoOnCast.out", "-XDrawDiagnostics", "InvalidRepAnnoOnCast.java");
    }
}
