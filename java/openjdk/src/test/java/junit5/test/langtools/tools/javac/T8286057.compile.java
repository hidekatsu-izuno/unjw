// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8286057.java
class Compilef488ff6ced15Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8286057.out",
                "T8286057.java:10:17: compiler.err.enum.cant.be.generic\nT8286057.java:11:18: compiler.err.enum.cant.be.generic\nT8286057.java:12:18: compiler.err.enum.cant.be.generic\n3 errors");
        fixture("T8286057.java",
                "\n\n\n\n\n\n\n\nclass EnumsCantBeGeneric {\n  public enum E1<> {}\n  public enum E2<T> {}\n  public enum E3<T, T> {}\n}\n");
        checkCompile(true, "T8286057.out", "-XDrawDiagnostics", "T8286057.java");
    }
}
