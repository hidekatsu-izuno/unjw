// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6326754.java
class Compile42a976d26237Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6326754.out",
                "T6326754.java:21:12: compiler.err.name.clash.same.erasure: TestConstructor(T), TestConstructor(K)\nT6326754.java:29:17: compiler.err.name.clash.same.erasure: setT(K), setT(T)\nT6326754.java:41:18: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T, T)\nT6326754.java:47:11: compiler.err.cant.apply.symbol: kindname.method, setT, java.lang.Object, compiler.misc.no.args, kindname.class, TestC<T>, (compiler.misc.arg.length.mismatch)\n- compiler.note.unchecked.filename: T6326754.java\n- compiler.note.unchecked.recompile\n4 errors\n");
        fixture("T6326754.java",
                "\n\n\n\n\n\n\n\n\n\nclass TestConstructor<T,K>{\n    T t;\n    K k;\n    public TestConstructor(T t,K k){\n        this.t =t;\n    }\n    public TestConstructor(K k){\n        this.k = k;\n        this.t = null;\n    }\n    public TestConstructor(T t){\n        this.t=t;\n        this.k=null;\n    }\n    public void setT(T t){\n        this.t=t;\n        this.k=null;\n    }\n    public void setT(K k){\n        this.k = k;\n        this.t = null;\n    }\n    public void setT(T t,K k){\n        this.t = t;\n        this.k = k;\n    }\n}\nclass TestC<T>{\n    T t;\n    public <T>void setT(T t){\n        this.t = t;\n    }\n}\npublic class T6326754{\n    public static void meth() {\n        TestC tC =new TestC();\n        tC.setT();\n        TestConstructor tc = new TestConstructor(\"saaa\");\n        tc.setT(\"sasa\");\n        TestC<Integer> tC1 = new TestC();\n        tC1.setT(545);\n    }\n}\n");
        checkCompile(true, "T6326754.out", "-XDrawDiagnostics", "-Xmaxerrs", "-1", "T6326754.java");
        checkCompile(true, "T6326754.out", "-XDrawDiagnostics", "-Xmaxerrs", "0", "T6326754.java");
        checkCompile(true, "T6326754.out", "-XDrawDiagnostics", "-Xmaxerrs", "10", "T6326754.java");
        checkCompile(true, "T6326754.out", "-XDrawDiagnostics", "T6326754.java");
    }
}
