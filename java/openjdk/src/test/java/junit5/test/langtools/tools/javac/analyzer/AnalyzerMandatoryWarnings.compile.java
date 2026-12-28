// OpenJDK 25 compiler fixture: test/langtools/tools/javac/analyzer/AnalyzerMandatoryWarnings.java
class Compilef0e363854f30Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/analyzer");
        fixture("AnalyzerMandatoryWarnings.out",
                "AnalyzerMandatoryWarnings.java:11:17: compiler.warn.has.been.deprecated: Depr, compiler.misc.unnamed.package\n1 warning\n");
        fixture("AnalyzerMandatoryWarnings.java",
                "\n\n\n\n\n\npublic class AnalyzerMandatoryWarnings {\n    private void test() {\n        Runnable r = new Runnable() {\n            public void run() {\n                Depr r;\n            }\n        };\n    }\n}\n@Deprecated class Depr {}\n");
        checkCompile(false, "AnalyzerMandatoryWarnings.out", "-Xlint:deprecation", "-XDrawDiagnostics", "-Xmaxwarns", "1", "-XDfind=lambda", "AnalyzerMandatoryWarnings.java");
    }
}
