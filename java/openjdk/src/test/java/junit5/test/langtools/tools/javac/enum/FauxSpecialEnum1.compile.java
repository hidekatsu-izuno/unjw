// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/FauxSpecialEnum1.java
class Compilecb7d948fb176Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("FauxSpecialEnum1.out",
                "FauxSpecialEnum1.java:14:5: compiler.err.does.not.override.abstract: compiler.misc.anonymous.class: FauxSpecialEnum1$2, test(), compiler.misc.anonymous.class: FauxSpecialEnum1$2\n1 error\n");
        fixture("FauxSpecialEnum1.java",
                "\n\n\n\n\n\n\n\n\npublic enum FauxSpecialEnum1 {\n    INFRARED {\n        void test() {System.out.println(\"Concrete test\");}\n    },\n    ULTRAVIOLET {\n        abstract void test();\n    };\n    abstract void test();\n}\n");
        checkCompile(true, "FauxSpecialEnum1.out", "-XDrawDiagnostics", "FauxSpecialEnum1.java");
    }
}
