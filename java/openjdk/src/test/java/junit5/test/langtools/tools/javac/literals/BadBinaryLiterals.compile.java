// OpenJDK 25 compiler fixture: test/langtools/tools/javac/literals/BadBinaryLiterals.java
class Compile8d2231c2a3d9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/literals");
        fixture("BadBinaryLiterals.7.out",
                "BadBinaryLiterals.java:10:22: compiler.err.illegal.digit.in.binary.literal\nBadBinaryLiterals.java:12:21: compiler.err.int.number.too.large: 111111111111111111111111111111111\nBadBinaryLiterals.java:14:21: compiler.err.int.number.too.large: 11111111111111111111111111111111111111111111111111111111111111111\nBadBinaryLiterals.java:15:27: compiler.err.expected: ';'\nBadBinaryLiterals.java:16:27: compiler.err.expected: ';'\nBadBinaryLiterals.java:16:30: compiler.err.expected: token.identifier\n6 errors\n");
        fixture("BadBinaryLiterals.java",
                "\n\n\n\n\n\n\npublic class BadBinaryLiterals {\n    int valid = 0b0;            // valid literal, illegal in source 6\n    int baddigit = 0b012;       // bad digit\n                    //aaaabbbbccccddddeeeeffffgggghhhh\n    int overflow1 = 0b111111111111111111111111111111111; // too long for int\n                    //aaaabbbbccccddddeeeeffffgggghhhhiiiijjjjkkkkllllmmmmnnnnoooopppp\n    int overflow2 = 0b11111111111111111111111111111111111111111111111111111111111111111L; // too long for long\n    float badfloat1 = 0b01.01;  // no binary floats\n    float badfloat2 = 0b01e01;  // no binary floats\n}\n");
        checkCompile(true, "BadBinaryLiterals.7.out", "-XDrawDiagnostics", "BadBinaryLiterals.java");
    }
}
