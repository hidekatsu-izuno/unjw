// OpenJDK 25 compiler fixture: test/langtools/tools/javac/analyzer/DiamondFields.java
class Compilee1790d85ff01Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/analyzer");
        fixture("DiamondFields.out",
                "DiamondFields.java:12:49: compiler.warn.diamond.redundant.args\nDiamondFields.java:13:49: compiler.warn.diamond.redundant.args\nDiamondFields.java:14:49: compiler.warn.diamond.redundant.args\nDiamondFields.java:15:49: compiler.warn.diamond.redundant.args\nDiamondFields.java:16:49: compiler.warn.diamond.redundant.args\nDiamondFields.java:19:41: compiler.warn.diamond.redundant.args\nDiamondFields.java:20:47: compiler.warn.diamond.redundant.args\nDiamondFields.java:21:53: compiler.warn.diamond.redundant.args\nDiamondFields.java:25:41: compiler.warn.diamond.redundant.args\nDiamondFields.java:26:47: compiler.warn.diamond.redundant.args\nDiamondFields.java:27:53: compiler.warn.diamond.redundant.args\n11 warnings\n");
        fixture("DiamondFields.java",
                "\n\n\n\n\n\n\nimport java.util.LinkedList;\nimport java.util.List;\n\npublic class DiamondFields {\n                List<String> f1 = new LinkedList<String>();\n    private     List<String> f2 = new LinkedList<String>();\n    static      List<String> f3 = new LinkedList<String>();\n    @Deprecated List<String> f4 = new LinkedList<String>();\n    final       List<String> f5 = new LinkedList<String>();\n\n    DiamondFields() {\n        List<String> l1 = new LinkedList<String>();\n        final List<String> l2 = new LinkedList<String>();\n        @Deprecated List<String> l3 = new LinkedList<String>();\n    }\n\n    void t() {\n        List<String> l1 = new LinkedList<String>();\n        final List<String> l2 = new LinkedList<String>();\n        @Deprecated List<String> l3 = new LinkedList<String>();\n    }\n}\n");
        checkCompile(false, "DiamondFields.out", "-XDfind=diamond", "-XDrawDiagnostics", "DiamondFields.java");
    }
}
