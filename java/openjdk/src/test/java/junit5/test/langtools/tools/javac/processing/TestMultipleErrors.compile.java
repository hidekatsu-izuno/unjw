// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/TestMultipleErrors.java
class Compilec3bc5324cd97Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing");
        fixture("TestMultipleErrors.out",
                "TestMultipleErrors.java:18:8: compiler.err.proc.messager: error1\nTestMultipleErrors.java:18:8: compiler.err.proc.messager: error2\nTestMultipleErrors.java:18:8: compiler.err.proc.messager: error3\nTestMultipleErrors.java:18:8: compiler.err.proc.messager: error4\n4 errors\n");
        fixture("TestMultipleErrors.java",
                "\n\n\n\n\n\n\n\n\n\nimport java.util.*;\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.*;\nimport javax.tools.Diagnostic.Kind;\nimport com.sun.source.util.TreePath;\nimport com.sun.source.util.Trees;\n\npublic class TestMultipleErrors extends JavacTestingAbstractProcessor {\n    @Override\n    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment roundEnv) {\n        for (Element root : roundEnv.getRootElements()) {\n            processingEnv.getMessager().printError(\"error1\", root);\n            processingEnv.getMessager().printError(\"error2\", root);\n\n            Trees trees = Trees.instance(processingEnv);\n            TreePath path = trees.getPath(root);\n\n            trees.printMessage(Kind.ERROR, \"error3\", path.getLeaf(), path.getCompilationUnit());\n            trees.printMessage(Kind.ERROR, \"error4\", path.getLeaf(), path.getCompilationUnit());\n        }\n        return true;\n    }\n}\n");
        helper("JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "TestMultipleErrors.java");
        checkCompile(true, "TestMultipleErrors.out", "-XDrawDiagnostics", "-processor", "TestMultipleErrors", "TestMultipleErrors.java");
    }
}
