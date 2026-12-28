// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/messager/MessagerBasics.java
class Compile1eed30ecc4a4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/messager");
        fixture("MessagerBasics.java",
                "\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\nimport java.util.Set;\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.*;\nimport javax.lang.model.util.*;\nimport static javax.tools.Diagnostic.Kind.*;\n\n@SupportedOptions(\"finalError\")\npublic class MessagerBasics extends JavacTestingAbstractProcessor {\n    public boolean process(Set<? extends TypeElement> annotations,\n                           RoundEnvironment roundEnv) {\n        if (roundEnv.processingOver()) {\n            if (processingEnv.getOptions().containsKey(\"finalError\"))\n                messager.printMessage(ERROR,   \"Does not compute\");\n            else {\n                messager.printMessage(NOTE,    \"Post no bills\");\n                messager.printMessage(WARNING, \"Beware the ides of March!\");\n            }\n        }\n        return true;\n    }\n}\n");
        fixture("MessagerBasics.out",
                "- compiler.err.proc.messager: Does not compute\n1 error\n");
        helper("JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "MessagerBasics.java");
        checkCompile(false, null, "-processor", "MessagerBasics", "-proc:only", "MessagerBasics.java");
        checkCompile(true, "MessagerBasics.out", "-XDrawDiagnostics", "-processor", "MessagerBasics", "-proc:only", "-AfinalError", "MessagerBasics.java");
        checkCompile(false, null, "-processor", "MessagerBasics", "MessagerBasics.java");
        checkCompile(true, "MessagerBasics.out", "-XDrawDiagnostics", "-processor", "MessagerBasics", "-AfinalError", "MessagerBasics.java");
    }
}
