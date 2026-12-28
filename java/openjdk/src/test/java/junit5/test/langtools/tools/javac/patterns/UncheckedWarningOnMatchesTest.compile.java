// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/UncheckedWarningOnMatchesTest.java
class Compile301828197b3eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("UncheckedWarningOnMatchesTest.out",
                "UncheckedWarningOnMatchesTest.java:14:13: compiler.err.instanceof.reifiable.not.safe: java.lang.Object, java.util.ArrayList<java.lang.Integer>\n1 error\n");
        fixture("UncheckedWarningOnMatchesTest.java",
                "\n\n\n\n\n\nimport java.util.ArrayList;\n\npublic class UncheckedWarningOnMatchesTest {\n\n    public static void meth() {\n\n        Object o = new ArrayList<UncheckedWarningOnMatchesTest>();\n        if (o instanceof ArrayList<Integer> ai) {  // unchecked conversion\n            System.out.println(\"Blah\");\n        }\n    }\n}\n");
        checkCompile(true, "UncheckedWarningOnMatchesTest.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "UncheckedWarningOnMatchesTest.java");
    }
}
