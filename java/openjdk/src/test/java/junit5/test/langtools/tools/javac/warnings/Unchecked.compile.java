// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/Unchecked.java
class Compiled8eb38412997Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("Unchecked.noLint.out",
                "- compiler.note.unchecked.filename: Unchecked.java\n- compiler.note.unchecked.recompile\n");
        fixture("Unchecked.java",
                "\n\n\n\n\n\n\n\nimport java.util.ArrayList;\nimport java.util.List;\n\n// control: this class should generate warnings\nclass Unchecked\n{\n    void m() {\n        List l = new ArrayList<String>();\n        l.add(\"abc\");\n    }\n}\n\n// tests: the warnings that would otherwise be generated should all be suppressed\n@SuppressWarnings(\"unchecked\")\nclass Unchecked2\n{\n    void m() {\n        List l = new ArrayList<String>();\n        l.add(\"abc\");\n    }\n}\n\nclass Unchecked3\n{\n    @SuppressWarnings(\"unchecked\")\n    void m() {\n        List l = new ArrayList<String>();\n        l.add(\"abc\");\n    }\n}\n\nclass Unchecked4\n{\n    void m() {\n        @SuppressWarnings(\"unchecked\")\n            class Inner {\n                void m() {\n                    List l = new ArrayList<String>();\n                    l.add(\"abc\");\n                }\n            }\n    }\n}\n\n// this class should produce warnings because @SuppressWarnings should not be inherited\nclass Unchecked5 extends Unchecked2\n{\n    void m() {\n        List l = new ArrayList<String>();\n        l.add(\"abc\");\n    }\n}\n");
        fixture("Unchecked.lintUnchecked.out",
                "Unchecked.java:17:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nUnchecked.java:58:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n2 warnings\n");
        fixture("Unchecked.lintAll.out",
                "Unchecked.java:16:9: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nUnchecked.java:17:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\nUnchecked.java:26:9: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nUnchecked.java:35:9: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nUnchecked.java:46:21: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nUnchecked.java:57:9: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nUnchecked.java:58:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.List\n7 warnings");
        fixture("suppress/pack/package-info.java", "/* /nodynamiccopyright/ */\n@DeprecatedClass\npackage pack;\n\nimport pack.DeprecatedClass;\n");
        checkCompile(false, "Unchecked.noLint.out", "-XDrawDiagnostics", "Unchecked.java");
        checkCompile(false, "Unchecked.lintUnchecked.out", "-Xlint:unchecked", "-XDrawDiagnostics", "Unchecked.java");
        checkCompile(false, "Unchecked.lintAll.out", "-Xlint:all", "-XDrawDiagnostics", "Unchecked.java");
    }
}
