// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6359951/T6359951.java
class Compile94b71f7f085dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6359951");
        fixture("T6359951.out",
                "T6359951.java:14:27: compiler.err.type.var.cant.be.deref\nT6359951.java:15:44: compiler.err.type.var.cant.be.deref\nT6359951.java:16:44: compiler.err.type.var.cant.be.deref\n3 errors\n");
        fixture("T6359951.java",
                "\n\n\n\n\n\n\n\n\npublic class T6359951 {\n    public static String x;\n    public static class C {}\n    class D<T> { }\n    class E<T> extends D<T.classOfT> {}\n    class F<T extends T6359951> extends D<T.x> {}\n    class G<T extends T6359951> extends D<T.C> {}\n}\n");
        checkCompile(true, "T6359951.out", "-XDrawDiagnostics", "T6359951.java");
    }
}
