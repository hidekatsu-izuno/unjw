// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/PrivateMethodReferenceWithTypeVarTest.java
class Compileb751a0d1a6c7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("PrivateMethodReferenceWithTypeVarTest.out",
                "PrivateMethodReferenceWithTypeVarTest.java:24:16: compiler.err.report.access: asString(), private, PrivateMethodReferenceWithTypeVarTest\nPrivateMethodReferenceWithTypeVarTest.java:28:16: compiler.err.report.access: asString2(java.lang.Object), private, PrivateMethodReferenceWithTypeVarTest\nPrivateMethodReferenceWithTypeVarTest.java:32:16: compiler.err.report.access: asString2(java.lang.Object), private, PrivateMethodReferenceWithTypeVarTest\n3 errors\n");
        fixture("PrivateMethodReferenceWithTypeVarTest.java",
                "\n\n\n\n\n\n\nimport java.util.function.*;\n\nclass PrivateMethodReferenceWithTypeVarTest {\n    class Foo<X> {\n        X get() { return null; }\n    }\n\n    private String asString() {\n        return \"bar\";\n    }\n\n    private String asString2(Object o) {\n        return \"bar\";\n    }\n\n    static <T extends PrivateMethodReferenceWithTypeVarTest> Function<T, String> m1() {\n        return T::asString;\n    }\n\n    static <T extends PrivateMethodReferenceWithTypeVarTest> Function<T, String> m2(T t) {\n        return t::asString2;\n    }\n\n    static Function<?, String> m2(Foo<? extends PrivateMethodReferenceWithTypeVarTest> foo) {\n        return foo.get()::asString2;\n    }\n}\n");
        checkCompile(true, "PrivateMethodReferenceWithTypeVarTest.out", "-XDrawDiagnostics", "PrivateMethodReferenceWithTypeVarTest.java");
    }
}
