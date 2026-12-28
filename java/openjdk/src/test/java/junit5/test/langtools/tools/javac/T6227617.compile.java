// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6227617.java
class Compiled7d3530c2d29Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6227617.java",
                "\n\n\n\n\n\n\nimport java.util.HashMap;\nimport java.util.Map;\n\nclass T6227617 {\n    void m() {\n        int i1 = 2;\n        int i2 = (int) i1;  // warn\n\n        float f1 = 1f;\n        int i3 = (int) f1;\n\n        String s = (String) \"\"; // warn\n        Object o = (Object) \"\";\n\n        Map<String, Integer> m = new HashMap<String, Integer>();\n        Integer I1 = (Integer) m.get(\"\"); // warn\n    }\n\n    // The following cause NPE in Attr with an Attr-based solution for -Xlint:cast\n    static final int i1 = Foo.i1;\n    static final String s = Foo.s;\n}\n\nclass Foo\n{\n    static final int i1 = (int) 1;\n    static final int i2 = (int) 1L;\n\n    static final String s = (String) \"abc\";\n}\n");
        fixture("T6227617.out",
                "T6227617.java:14:18: compiler.warn.redundant.cast: int\nT6227617.java:19:20: compiler.warn.redundant.cast: java.lang.String\nT6227617.java:23:22: compiler.warn.redundant.cast: java.lang.Integer\nT6227617.java:33:27: compiler.warn.redundant.cast: int\nT6227617.java:36:29: compiler.warn.redundant.cast: java.lang.String\n5 warnings\n");
        checkCompile(false, null, "-Werror", "T6227617.java");
        checkCompile(false, "T6227617.out", "-XDrawDiagnostics", "-Xlint:cast", "T6227617.java");
    }
}
