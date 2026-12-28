// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8161985/T8161985a.java
class Compilecf5cce46dc1aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8161985");
        fixture("T8161985a.out",
                "T8161985a.java:14:17: compiler.err.override.meth: (compiler.misc.cant.override: getClass(), T8161985, getClass(), java.lang.Object), final\n1 error\n");
        fixture("T8161985a.java",
                "\n\n\n\n\n\n\nclass T8161985 {\n    public static void meth() {\n        T8161985 t = new T8161985();\n        t.getClass();\n\n    }\n    public void getClass() {\n        Fred1 f = new Fred1();\n        System.out.println( \"fred classname: \" + f.getClassName());\n    }\n\n\n    abstract class Fred {\n        public String getClassName() {\n            return this.getClass().getSimpleName();\n        }\n    }\n\n    class Fred1 extends Fred {\n    }\n}\n");
        checkCompile(true, "T8161985a.out", "-XDrawDiagnostics", "T8161985a.java");
    }
}
