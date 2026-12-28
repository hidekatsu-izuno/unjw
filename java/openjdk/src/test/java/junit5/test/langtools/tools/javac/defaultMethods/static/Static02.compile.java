// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/static/Static02.java
class Compile35642f67c6e8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/static");
        fixture("Static02.out",
                "Static02.java:17:15: compiler.err.illegal.static.intf.meth.call: Static02.I\n1 error\n");
        fixture("Static02.java",
                "\n\n\n\n\n\n\nclass Static02 {\n\n    interface I {\n        public static void test() { }\n    }\n\n    public static void meth() {\n        I.test(); //ok\n        I i = new I() {};\n        i.test(); //no!\n    }\n}\n");
        checkCompile(true, "Static02.out", "-XDrawDiagnostics", "-XDallowStaticInterfaceMethods", "Static02.java");
    }
}
