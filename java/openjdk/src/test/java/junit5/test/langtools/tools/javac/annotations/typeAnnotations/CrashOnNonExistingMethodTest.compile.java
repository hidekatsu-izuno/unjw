// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/CrashOnNonExistingMethodTest.java
class Compile7e6edc5f7ddbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations");
        fixture("CrashOnNonExistingMethodTest.out",
                "CrashOnNonExistingMethodTest.java:20:37: compiler.err.cant.resolve.location.args.params: kindname.method, nonNullIdentity, java.lang.Object, compiler.misc.type.null, (compiler.misc.location: kindname.class, CrashOnNonExistingMethodTest, null)\n1 error\n");
        fixture("CrashOnNonExistingMethodTest.java",
                "\n\n\n\n\n\n\nimport static java.lang.annotation.ElementType.TYPE_USE;\nimport java.lang.annotation.Target;\n\nclass CrashOnNonExistingMethodTest {\n    @Target(TYPE_USE)\n    @interface Nullable {}\n\n    static <T extends @Nullable Object> T identity(T t) {\n        return t;\n    }\n\n    static void test() {\n        CrashOnNonExistingMethodTest.<@Nullable Object>nonNullIdentity(null);\n    }\n}\n");
        checkCompile(true, "CrashOnNonExistingMethodTest.out", "-XDrawDiagnostics", "-XDdev", "CrashOnNonExistingMethodTest.java");
    }
}
