// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8257037/T8257037.java
class Compileb693aa43e24bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8257037");
        fixture("T8257037.out",
                "T8257037.java:9:42: compiler.warn.has.been.deprecated: <T>T8257037_GenericClass(), T8257037_GenericClass\n1 warning\n");
        fixture("T8257037.java",
                "\n\n\n\n\n\n\npublic class T8257037 {\n    T8257037_GenericClass<Object> test = new T8257037_GenericClass<>(); // use diamond\n}\n\nclass T8257037_GenericClass<T> {\n    @Deprecated\n    public T8257037_GenericClass() {}\n}\n");
        checkCompile(false, "T8257037.out", "-Xlint", "-XDrawDiagnostics", "T8257037.java");
    }
}
