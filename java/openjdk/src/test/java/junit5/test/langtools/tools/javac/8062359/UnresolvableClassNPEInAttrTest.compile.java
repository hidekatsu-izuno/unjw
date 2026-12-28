// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8062359/UnresolvableClassNPEInAttrTest.java
class Compile8cc5c8d3e3d8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8062359");
        fixture("UnresolvableClassNPEInAttrTest.out",
                "UnresolvableClassNPEInAttrTest.java:11:13: compiler.err.cant.resolve.location: kindname.class, Undefined, , , (compiler.misc.location: kindname.class, UnresolvableClassNPEInAttrTest, null)\n1 error\n");
        fixture("UnresolvableClassNPEInAttrTest.java",
                "\n\n\n\n\n\n\n\npublic class UnresolvableClassNPEInAttrTest {\n    public static void meth() {\n        new Undefined() {\n            void test() {\n                new Object() {};\n            }\n        };\n    }\n}\n");
        checkCompile(true, "UnresolvableClassNPEInAttrTest.out", "-XDrawDiagnostics", "UnresolvableClassNPEInAttrTest.java");
    }
}
