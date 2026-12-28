// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7034019/T7034019d.java
class Compile686098998d52Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7034019");
        fixture("T7034019d.out",
                "T7034019d.java:18:21: compiler.err.name.clash.same.erasure.no.override: foo, , T7034019c.B, foo, , T7034019c.A\nT7034019d.java:20:13: compiler.err.ref.ambiguous: foo, kindname.method, <T>foo(), T7034019c.B, kindname.method, <T>foo(), T7034019c.A\n2 errors\n");
        fixture("T7034019d.java",
                "\n\n\n\n\n\n\n\nclass T7034019c {\n    interface A {\n        abstract <T extends Number> T foo();\n    }\n\n    interface B {\n        abstract <T> T foo();\n    }\n\n    static abstract class E implements A,B {\n        void test() {\n            foo();\n        }\n    }\n}\n");
        checkCompile(true, "T7034019d.out", "-XDrawDiagnostics", "T7034019d.java");
    }
}
