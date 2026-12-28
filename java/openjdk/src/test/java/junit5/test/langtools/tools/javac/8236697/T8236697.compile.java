// OpenJDK 25 compiler fixture: test/langtools/tools/javac/8236697/T8236697.java
class Compile898dc0f7f5eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/8236697");
        fixture("T8236697.out",
                "T8236697.java:10:19: compiler.err.override.incompatible.ret: (compiler.misc.clashes.with: iterator(), T8236697, iterator(), java.lang.Iterable), Cyclic, java.util.Iterator\n1 error");
        fixture("T8236697.java",
                "\n\n\n\n\n\n\ninterface T8236697 extends Iterable {\n\n    public Cyclic iterator();\n\n}\n");
        fixture("Cyclic.jcod", "class Cyclic {\n  0xCAFEBABE;\n  0; // minor version\n  57; // version\n  [] { // Constant Pool\n    ; // first element is empty\n    class #2; // #1\n    Utf8 \"Cyclic\"; // #2\n    class #4; // #3\n    Utf8 \"java/lang/Object\"; // #4\n  } // Constant Pool\n\n  0x0600; // access\n  #1;// this_cpx\n  #3;// super_cpx\n\n  [] { // Interfaces\n    #1;\n  } // Interfaces\n\n  [] { // fields\n  } // fields\n\n  [] { // methods\n  } // methods\n\n  [] { // Attributes\n  } // Attributes\n} // end class Cyclic\n");
        assemble("jcoder", "Cyclic.jcod");
        checkCompile(true, "T8236697.out", "-XDrawDiagnostics", "T8236697.java");
    }
}
