// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/typeInference/InferenceTest6.java
class Compilee093e4223414Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/typeInference");
        fixture("InferenceTest6.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\npublic class InferenceTest6 {\n    public static void main(String[] args) {\n        InferenceTest6 test = new InferenceTest6();\n        test.method1(n -> {});\n        test.method1((SAM1<String>)n -> {});\n        test.method1((SAM1<Integer>)n -> {n++;});\n        test.method1((SAM1<Comparator<String>>)n -> {List<String> list = Arrays.asList(\"string1\", \"string2\"); Collections.sort(list,n);});\n        test.method1((SAM1<Thread>)n -> {n.start();});\n    }\n\n    interface SAM1<X> {\n        void m1(X arg);\n    }\n\n    <X> void method1(SAM1<X> s) {}\n}\n");
        checkCompile(false, null, "-XDrawDiagnostics", "InferenceTest6.java");
    }
}
