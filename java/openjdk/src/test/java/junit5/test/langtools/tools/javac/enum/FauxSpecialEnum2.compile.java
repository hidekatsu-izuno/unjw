// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/FauxSpecialEnum2.java
class Compile280276646543Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("FauxSpecialEnum2.out",
                "FauxSpecialEnum2.java:12:5: compiler.err.does.not.override.abstract: compiler.misc.anonymous.class: FauxSpecialEnum2$1, test(), compiler.misc.anonymous.class: FauxSpecialEnum2$1\n1 error\n");
        fixture("FauxSpecialEnum2.java",
                "\n\n\n\n\n\n\n\n\npublic enum FauxSpecialEnum2 {\n    XRAY,\n    GAMMA {\n        abstract void test();\n    };\n}\n");
        checkCompile(true, "FauxSpecialEnum2.out", "-XDrawDiagnostics", "FauxSpecialEnum2.java");
    }
}
