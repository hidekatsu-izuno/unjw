// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8314423.java
class Compile95421644e848Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8314423.out",
                "T8314423.java:15:24: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.unnamed.variables), 21, 22\n1 error\n");
        fixture("T8314423.java",
                "\n\n\n\n\n\n\n\npublic class T8314423 {\n    record R1() {}\n    record R2() {}\n\n    static void test(Object obj) {\n        switch (obj) {\n            case R1(), R2() -> System.out.println(\"R1 or R2\");\n            default -> System.out.println(\"other\");\n        }\n    }\n\n    public static void main(String[] args) {\n        test(new R1());\n    }\n}\n");
        checkCompile(true, "T8314423.out", "-XDrawDiagnostics", "--release", "21", "T8314423.java");
        checkCompile(false, null, "T8314423.java");
    }
}
