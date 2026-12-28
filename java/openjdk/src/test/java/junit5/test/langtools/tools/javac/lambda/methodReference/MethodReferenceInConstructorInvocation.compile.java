// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodReferenceInConstructorInvocation.java
class Compileeabe6d1ee972Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodReferenceInConstructorInvocation.out",
                "MethodReferenceInConstructorInvocation.java:20:21: compiler.err.cant.ref.before.ctor.called: super\nMethodReferenceInConstructorInvocation.java:24:30: compiler.err.cant.ref.before.ctor.called: super\n2 errors\n");
        fixture("MethodReferenceInConstructorInvocation.java",
                "\n\n\n\n\n\n\nimport java.util.function.Supplier;\n\npublic class MethodReferenceInConstructorInvocation {\n    interface Bar {\n        default String getString() {\n            return \"\";\n        }\n    }\n\n    static class Foo implements Bar {\n\n        Foo() {\n            this(Bar.super::getString);\n        }\n        Foo(Supplier<String> sString) {}\n\n        Foo(int i) { this(Bar.super.getString()); }\n        Foo(String s) {}\n    }\n}\n");
        checkCompile(true, "MethodReferenceInConstructorInvocation.out", "-XDrawDiagnostics", "MethodReferenceInConstructorInvocation.java");
    }
}
