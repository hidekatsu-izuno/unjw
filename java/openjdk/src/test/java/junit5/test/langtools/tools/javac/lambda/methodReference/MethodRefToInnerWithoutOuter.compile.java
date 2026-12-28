// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodRefToInnerWithoutOuter.java
class Compilea172d75d1291Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodRefToInnerWithoutOuter.out",
                "MethodRefToInnerWithoutOuter.java:22:31: compiler.err.non-static.cant.be.ref: kindname.variable, this\n1 error\n");
        fixture("MethodRefToInnerWithoutOuter.java",
                "\n\n\n\n\n\n\nimport java.util.List;\nimport java.util.ArrayList;\n\nclass MethodRefToInnerBase {\n    class TestString {\n        String str;\n        TestString(String strin) {\n            str = strin;\n        }\n    }\n}\npublic class MethodRefToInnerWithoutOuter extends MethodRefToInnerBase {\n    public static void meth() {\n        List<String> list = new ArrayList<>();\n        list.stream().forEach(TestString::new);\n    }\n}\n");
        checkCompile(true, "MethodRefToInnerWithoutOuter.out", "-XDrawDiagnostics", "MethodRefToInnerWithoutOuter.java");
    }
}
