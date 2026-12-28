// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6231847.java
class Compile000cb96d4bacTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6231847.out",
                "T6231847.java:14:21: compiler.err.anon.class.impl.intf.no.typeargs\nT6231847.java:15:30: compiler.err.anon.class.impl.intf.no.args\nT6231847.java:16:16: compiler.err.anon.class.impl.intf.no.qual.for.new\nT6231847.java:17:16: compiler.err.anon.class.impl.intf.no.qual.for.new\nT6231847.java:17:41: compiler.err.anon.class.impl.intf.no.args\nT6231847.java:17:23: compiler.err.anon.class.impl.intf.no.typeargs\nT6231847.java:18:16: compiler.err.qualified.new.of.static.class: T6231847.T6231847C\nT6231847.java:18:34: compiler.err.illegal.qual.not.icls: T6231847.T6231847C\n8 errors\n");
        fixture("T6231847.java",
                "\n\n\n\n\n\n\n\nclass T6231847 {\n    interface T6231847I {}\n    static class T6231847C {}\n\n    T6231847 t;\n    Object o = new <Object> T6231847I() {};\n    Object p = new T6231847I(o) {};\n    Object q = t.new T6231847I() {};\n    Object r = t.new <Object> T6231847I(o) {};\n    Object s = t.new T6231847C() {};\n}\n");
        checkCompile(true, "T6231847.out", "-XDdev", "-XDrawDiagnostics", "T6231847.java");
    }
}
