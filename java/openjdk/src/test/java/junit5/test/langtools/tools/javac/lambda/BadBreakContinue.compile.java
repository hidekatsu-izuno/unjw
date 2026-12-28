// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadBreakContinue.java
class Compile2fdc4b1be562Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadBreakContinue.out",
                "BadBreakContinue.java:16:21: compiler.err.break.outside.switch.loop\nBadBreakContinue.java:17:21: compiler.err.cont.outside.loop\nBadBreakContinue.java:19:27: compiler.err.break.outside.switch.loop\nBadBreakContinue.java:20:27: compiler.err.cont.outside.loop\nBadBreakContinue.java:25:29: compiler.err.undef.label: loop\nBadBreakContinue.java:26:29: compiler.err.undef.label: loop\nBadBreakContinue.java:28:35: compiler.err.undef.label: loop\nBadBreakContinue.java:29:35: compiler.err.undef.label: loop\nBadBreakContinue.java:36:29: compiler.err.break.outside.switch.loop\nBadBreakContinue.java:37:29: compiler.err.cont.outside.loop\nBadBreakContinue.java:39:35: compiler.err.break.outside.switch.loop\nBadBreakContinue.java:40:35: compiler.err.cont.outside.loop\n12 errors\n");
        fixture("BadBreakContinue.java",
                "\n\n\n\n\n\n\n\n\nclass BadBreakContinue {\n\n    static interface SAM {\n       void m();\n    }\n\n    SAM s1 = ()-> { break; };\n    SAM s2 = ()-> { continue; };\n    SAM s3 = ()-> {\n        SAM s3_1 = ()-> { break; };\n        SAM s3_2 = ()-> { continue; };\n    };\n\n    void testLabelled() {\n        loop: while (true) {\n            SAM s1 = ()-> { break loop; };\n            SAM s2 = ()-> { continue loop; };\n            SAM s3 = ()-> {\n                SAM s3_1 = ()-> { break loop; };\n                SAM s3_2 = ()-> { continue loop; };\n            };\n        }\n    }\n\n    void testNonLabelled() {\n        while (true) {\n            SAM s1 = ()-> { break; };\n            SAM s2 = ()-> { continue; };\n            SAM s3 = ()-> {\n                SAM s3_1 = ()-> { break; };\n                SAM s3_2 = ()-> { continue; };\n            };\n        }\n    }\n}\n");
        checkCompile(true, "BadBreakContinue.out", "-XDrawDiagnostics", "BadBreakContinue.java");
    }
}
