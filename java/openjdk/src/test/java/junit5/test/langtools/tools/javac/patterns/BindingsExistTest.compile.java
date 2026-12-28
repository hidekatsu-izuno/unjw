// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/BindingsExistTest.java
class Compile1514779191bbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("BindingsExistTest.out",
                "BindingsExistTest.java:9:61: compiler.err.match.binding.exists\nBindingsExistTest.java:11:36: compiler.err.match.binding.exists\nBindingsExistTest.java:16:35: compiler.err.already.defined: kindname.variable, k, kindname.method, t(java.lang.Object,java.lang.Object)\nBindingsExistTest.java:19:34: compiler.err.already.defined: kindname.variable, s2, kindname.method, t(java.lang.Object,java.lang.Object)\nBindingsExistTest.java:22:20: compiler.err.already.defined: kindname.variable, s3, kindname.method, t(java.lang.Object,java.lang.Object)\nBindingsExistTest.java:28:16: compiler.err.already.defined: kindname.variable, s4, kindname.method, t(java.lang.Object,java.lang.Object)\n6 errors\n");
        fixture("BindingsExistTest.java",
                "\n\n\n\n\n\npublic class BindingsExistTest {\n    public void t(Object o1, Object o2) {\n        if (o1 instanceof String k && o2 instanceof Integer k) {}\n\n        if (o1 instanceof String k || o2 instanceof Integer k) {}\n\n        if (!(o1 instanceof String k)) {\n            return ;\n        }\n        if (o1 instanceof Integer k) {}\n\n        String s2 = \"\";\n        if (o1 instanceof String s2) {}\n\n        if (o1 instanceof String s3) {\n            String s3 = \"\";\n        }\n\n        if (!(o1 instanceof String s4)) {\n            return ;\n        }\n        String s4 = \"\";\n    }\n}\n");
        checkCompile(true, "BindingsExistTest.out", "-XDrawDiagnostics", "BindingsExistTest.java");
    }
}
