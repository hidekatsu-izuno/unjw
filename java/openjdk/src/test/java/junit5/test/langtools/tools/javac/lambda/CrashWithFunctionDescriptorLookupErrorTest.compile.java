// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/CrashWithFunctionDescriptorLookupErrorTest.java
class Compilebecce80aa9c7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("CrashWithFunctionDescriptorLookupErrorTest.out",
                "CrashWithFunctionDescriptorLookupErrorTest.java:13:9: compiler.err.ref.ambiguous: test, kindname.method, test(CrashWithFunctionDescriptorLookupErrorTest.A<?>), CrashWithFunctionDescriptorLookupErrorTest, kindname.method, test(CrashWithFunctionDescriptorLookupErrorTest.B<?>), CrashWithFunctionDescriptorLookupErrorTest\n1 error\n");
        fixture("CrashWithFunctionDescriptorLookupErrorTest.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\nclass CrashWithFunctionDescriptorLookupErrorTest {\n    void m() {\n        List<X> list = List.of(new X());\n        test(list.get(0));\n    }\n\n    void test(A<?> a) { }\n    void test(B<?> b) { }\n\n    interface A<T extends A<T>> { T a(); }\n    interface B<T extends B<T>> { T b(); }\n    class X implements A<X>, B<X> {\n        public X a() { return null; }\n        public X b() { return null; }\n    }\n}\n");
        checkCompile(true, "CrashWithFunctionDescriptorLookupErrorTest.out", "-XDrawDiagnostics", "CrashWithFunctionDescriptorLookupErrorTest.java");
    }
}
