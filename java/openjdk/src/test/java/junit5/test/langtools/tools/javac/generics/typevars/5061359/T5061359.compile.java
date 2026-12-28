// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/typevars/5061359/T5061359.java
class Compile02ade79bcfc4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/typevars/5061359");
        fixture("T5061359.out",
                "T5061359.java:11:10: compiler.err.ref.ambiguous: Inner, kindname.class, Base.Inner, Base, kindname.class, Intf.Inner, Intf\n1 error\n");
        fixture("T5061359.java",
                "\n\n\n\n\n\n\nclass Test<T extends Base & Intf> {\n    public void foo() {\n        T t = null;\n        T.Inner inner = null; // This should be an ambiguous error\n    }\n\n}\n\nclass Base {\n    static class Inner {}\n}\n\ninterface Intf {\n    class Inner {}\n}\n");
        checkCompile(true, "T5061359.out", "-XDrawDiagnostics", "T5061359.java");
    }
}
