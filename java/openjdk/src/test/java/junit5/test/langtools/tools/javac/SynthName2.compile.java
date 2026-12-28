// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SynthName2.java
class Compile0cb1fb233f74Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("SynthName2.out",
                "SynthName2.java:33:9: compiler.err.cannot.generate.class: InnClass, (compiler.misc.synthetic.name.conflict: val$zzz, InnClass)\nSynthName2.java:34:17: compiler.err.cannot.generate.class: InnClass, (compiler.misc.synthetic.name.conflict: val$prm1, InnClass)\nSynthName2.java:35:17: compiler.err.cannot.generate.class: InnClass, (compiler.misc.synthetic.name.conflict: val$zzz, InnClass)\n3 errors\n");
        fixture("SynthName2.java",
                "\n\n\n\n\n\n\n\n\nimport java.io.PrintStream;\n\nclass SynthName2 {\n    public static void meth(String args[]) {\n        run(args, System.out);\n    }\n    public static void run(String args[],PrintStream out) {\n        int  res1, res2;\n        Intf ob = meth(1, 2);\n\n        res1 = ob.getFirst();\n        res2 = ob.getSecond();\n\n        if ( res1 == 1 && res2 == 2 )\n            return;\n        out.println(\"Failed:  res1=\" + res1 + \", res2=\" + res2);\n        throw new Error(\"test failed!\");\n    }\n    interface Intf {\n        int getFirst();\n        int getSecond();\n    }\n    static Intf meth(final int prm1, final int zzz) {\n        class InnClass implements Intf {\n            int val$prm1 = prm1;\n            int val$zzz  = zzz;\n            int locVar;\n            public int getFirst() {\n                locVar = val$prm1;\n                return prm1;\n            }\n            public int getSecond() {\n                return zzz;\n            }\n        }\n        return new InnClass();\n    }\n}\n");
        checkCompile(true, "SynthName2.out", "-XDrawDiagnostics", "SynthName2.java");
    }
}
