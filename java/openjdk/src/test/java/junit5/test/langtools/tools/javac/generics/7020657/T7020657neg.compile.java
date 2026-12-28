// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7020657/T7020657neg.java
class Compile4c97f18a8e5dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7020657");
        fixture("T7020657neg.out",
                "T7020657neg.java:22:5: compiler.err.name.clash.same.erasure.no.override: get, java.util.List<java.lang.Integer>, T7020657neg.B, get, java.util.List<java.lang.String>, T7020657neg.A\n1 error\n");
        fixture("T7020657neg.java",
                "\n\n\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T7020657neg {\n    interface A {\n        int get(List<String> l);\n    }\n\n    interface B  {\n        int get(List<Integer> l);\n    }\n\n    interface C extends A, B { }\n}\n");
        checkCompile(true, "T7020657neg.out", "-XDrawDiagnostics", "T7020657neg.java");
    }
}
