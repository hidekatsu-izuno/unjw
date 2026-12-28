// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchexpr/BooleanNumericNonNumeric.java
class Compile2646f89a81f0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchexpr");
        fixture("BooleanNumericNonNumeric.out",
                "BooleanNumericNonNumeric.java:11:20: compiler.err.operator.cant.be.applied.1: +, int, boolean\nBooleanNumericNonNumeric.java:19:15: compiler.err.cant.deref: int\n2 errors\n");
        fixture("BooleanNumericNonNumeric.java",
                "\n\n\n\n\n\n\npublic class BooleanNumericNonNumeric {\n\n    private void test(boolean b, int i) {\n        int r1 = 1 + (b ? switch (i) { //boolean, error\n            default -> true;\n        } : false);\n        int r2 = 1 + (b ? switch (i) { //int, ok\n            default -> 0;\n        } : 1);\n        (b ? switch (i) { //int, error\n            default -> 0;\n        } : 1).toString();\n        (b ? switch (i) { //\"object\", ok\n            case 0 -> true;\n            default -> 0;\n        } : 1).toString();\n    }\n\n}\n");
        checkCompile(true, "BooleanNumericNonNumeric.out", "-XDrawDiagnostics", "BooleanNumericNonNumeric.java");
    }
}
