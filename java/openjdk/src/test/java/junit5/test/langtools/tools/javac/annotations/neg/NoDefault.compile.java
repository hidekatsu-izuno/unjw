// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/NoDefault.java
class Compile7762b83c7350Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("NoDefault.out",
                "NoDefault.java:8:17: compiler.err.mod.not.allowed.here: default\nNoDefault.java:8:21: compiler.err.intf.meth.cant.have.body\n2 errors");
        fixture("NoDefault.java",
                "\n\n\n\n\n\n@interface NoDefault {\n    default int m() {return 0;}\n}\n");
        fixture("bar/package-info.java", "/* /nodynamiccopyright/ */\n\n@java.lang.annotation.Documented\npackage bar;\n");
        checkCompile(true, "NoDefault.out", "-XDrawDiagnostics", "NoDefault.java");
    }
}
