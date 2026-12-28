// OpenJDK 25 compiler fixture: test/langtools/tools/javac/processing/messager/6362067/T6362067.java
class Compile3479781d635dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/processing/messager/6362067");
        fixture("T6362067.java",
                "\n\n\n\n\n\n\n\n\n\n\nimport java.util.Set;\nimport javax.annotation.processing.*;\nimport javax.lang.model.element.*;\nimport static javax.tools.Diagnostic.Kind.*;\n\n@Deprecated // convenient test annotations\n@SuppressWarnings({\"\"})\npublic class T6362067 extends JavacTestingAbstractProcessor {\n    public boolean process(Set<? extends TypeElement> annos,\n                           RoundEnvironment roundEnv) {\n\n        for (Element e: roundEnv.getRootElements()) {\n            messager.printNote(\"note:elem\", e);\n            for (AnnotationMirror a: e.getAnnotationMirrors()) {\n                messager.printMessage(NOTE, \"note:anno\", e, a);\n                for (AnnotationValue v: a.getElementValues().values()) {\n                    messager.printMessage(NOTE, \"note:value\", e, a, v);\n                }\n            }\n        }\n\n        if (roundEnv.processingOver())\n            messager.printMessage(NOTE, \"note:nopos\");\n        return true;\n    }\n}\n");
        fixture("T6362067.out",
                "T6362067.java:19:8: compiler.note.proc.messager: note:elem\nT6362067.java:17:1: compiler.note.proc.messager: note:anno\nT6362067.java:18:1: compiler.note.proc.messager: note:anno\nT6362067.java:18:19: compiler.note.proc.messager: note:value\n- compiler.note.proc.messager: note:nopos\n");
        helper("JavacTestingAbstractProcessor.java");
        checkCompile(false, null, "-proc:none", "JavacTestingAbstractProcessor.java", "T6362067.java");
        checkCompile(false, null, "-processor", "T6362067", "-proc:only", "T6362067.java");
        checkCompile(false, "T6362067.out", "-XDrawDiagnostics", "-processor", "T6362067", "-proc:only", "T6362067.java");
    }
}
