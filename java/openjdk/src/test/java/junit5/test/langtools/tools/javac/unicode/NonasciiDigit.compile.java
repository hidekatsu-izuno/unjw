// OpenJDK 25 compiler fixture: test/langtools/tools/javac/unicode/NonasciiDigit.java
class Compileab569df66622Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/unicode");
        fixture("NonasciiDigit.out",
                "NonasciiDigit.java:12:18: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:13:19: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:14:18: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:16:21: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:17:23: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:18:25: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:19:23: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:20:22: compiler.err.illegal.nonascii.digit\nNonasciiDigit.java:21:21: compiler.err.illegal.nonascii.digit\n9 errors\n");
        fixture("NonasciiDigit.java",
                "\n\n\n\n\n\n\n\npublic class NonasciiDigit {\n    public static void meth() {\n        // error: only ASCII allowed in constants\n        int i1 = \\uff11;\n        int i2 = 1\\uff11;\n        int i3 = \\ud835\\udfff;\n        // error: floating literals use ascii only\n        double d1 = \\uff11.0;\n        double d2 = 0.\\uff11;\n        double d3 = 0x0P\\uff11;\n        double d4 = 0E\\uff11;\n        double d5 = .\\uff11;\n        double d6 = \\ud835\\udfff.0;\n    }\n}\n");
        checkCompile(true, "NonasciiDigit.out", "-XDrawDiagnostics", "NonasciiDigit.java");
    }
}
