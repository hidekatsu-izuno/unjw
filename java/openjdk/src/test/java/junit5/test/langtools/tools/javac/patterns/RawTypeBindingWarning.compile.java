// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/RawTypeBindingWarning.java
class Compile313535fba74eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("RawTypeBindingWarning.out",
                "RawTypeBindingWarning.java:10:29: compiler.warn.raw.class.use: RawTypeBindingWarning, RawTypeBindingWarning<T>\nRawTypeBindingWarning.java:14:18: compiler.warn.raw.class.use: RawTypeBindingWarning, RawTypeBindingWarning<T>\nRawTypeBindingWarning.java:18:18: compiler.warn.raw.class.use: RawTypeBindingWarning, RawTypeBindingWarning<T>\n3 warnings\n");
        fixture("RawTypeBindingWarning.java",
                "\n\n\n\n\n\n\npublic class RawTypeBindingWarning<T> {\n    public static boolean t(Object o) {\n        return o instanceof RawTypeBindingWarning w;\n    }\n    public static void t2(Object o) {\n        switch (o) {\n            case RawTypeBindingWarning w -> {}\n            default -> {}\n        }\n        switch (o) {\n            case RawTypeBindingWarning w when w == null -> {}\n            default -> {}\n        }\n    }\n}\n");
        checkCompile(false, "RawTypeBindingWarning.out", "-Xlint:rawtypes", "-XDrawDiagnostics", "RawTypeBindingWarning.java");
    }
}
