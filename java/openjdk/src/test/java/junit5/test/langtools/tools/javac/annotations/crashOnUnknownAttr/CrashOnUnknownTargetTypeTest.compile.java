// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/crashOnUnknownAttr/CrashOnUnknownTargetTypeTest.java
class Compile6e4fa348f79fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/crashOnUnknownAttr");
        fixture("CrashOnUnknownTargetTypeTest.out",
                "- compiler.warn.unknown.enum.constant: ElementType.class, java.lang.annotation.ElementType, NO_SUCH\n- compiler.warn.unknown.enum.constant: String.class, java.lang.annotation.ElementType, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:10:5: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:11:5: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:12:14: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:15:5: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:16:5: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:17:17: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:18:5: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:19:14: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\nCrashOnUnknownTargetTypeTest.java:13:9: compiler.err.annotation.unrecognized.attribute.name: A, NO_SUCH\n9 errors\n2 warnings\n");
        fixture("CrashOnUnknownTargetTypeTest.java",
                "\n\n\n\n\n\n\n\npublic class CrashOnUnknownTargetTypeTest {\n    @A Object o;\n    @A void m() {}\n    void foo(@A int a) {\n        @A int i = 0;\n    }\n    @A CrashOnUnknownTargetTypeTest() {}\n    @A @interface B {}\n    class Inner<@A T> {}\n    @A class Inner2 {}\n    record R(@A int i) {}\n}\n");
        checkCompile(true, "CrashOnUnknownTargetTypeTest.out", "-XDrawDiagnostics", "CrashOnUnknownTargetTypeTest.java");
    }
}
