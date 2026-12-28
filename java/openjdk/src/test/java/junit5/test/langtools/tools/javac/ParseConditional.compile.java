// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ParseConditional.java
class Compilecdfdd0ed537fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ParseConditional.out",
                "ParseConditional.java:23:23: compiler.err.unexpected.type: kindname.variable, kindname.value\n1 error\n");
        fixture("ParseConditional.java",
                "\n\n\n\n\n\n\n\n\n\npublic class ParseConditional {\n    public static void meth() {\n        boolean condition = true;\n        int a = 1;\n        int b = 2;\n        int c = 3;\n        int d = 4;\n        // The following line should give an error because the conditional ?: operator\n        // is higher priority than the final assignment operator, between c and d.\n        // As such, the correct parsing is:\n        //   a = (condition ? b = c : c) = d;\n        // and it is illegal to try and assign to the value of the conditional expression.\n        a = condition ? b = c : c = d;\n    }\n}\n");
        checkCompile(true, "ParseConditional.out", "-XDrawDiagnostics", "ParseConditional.java");
    }
}
