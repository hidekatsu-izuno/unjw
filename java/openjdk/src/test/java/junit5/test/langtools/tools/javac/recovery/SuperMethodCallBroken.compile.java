// OpenJDK 25 compiler fixture: test/langtools/tools/javac/recovery/SuperMethodCallBroken.java
class Compile9d5cae99127fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/recovery");
        fixture("SuperMethodCallBroken.out",
                "SuperMethodCallBroken.java:8:53: compiler.err.cant.resolve: kindname.class, Undef, , \n1 error\n");
        fixture("SuperMethodCallBroken.java",
                "\n\n\n\n\n\n\npublic abstract class SuperMethodCallBroken extends Undef implements I, java.util.List<String> {\n    public void test() {\n        I.super.test();\n    }\n}\ninterface I {\n    public default void test() {}\n}\n");
        checkCompile(true, "SuperMethodCallBroken.out", "-XDdev", "-XDrawDiagnostics", "SuperMethodCallBroken.java");
    }
}
