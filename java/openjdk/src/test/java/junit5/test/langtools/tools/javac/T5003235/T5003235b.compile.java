// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T5003235/T5003235b.java
class Compile806f970a6be4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T5003235");
        fixture("T5003235b.out",
                "T5003235b.java:28:56: compiler.err.not.def.access.class.intf.cant.access: k, Outer.Inner\nT5003235b.java:29:56: compiler.err.not.def.access.class.intf.cant.access: l, Outer.Inner\nT5003235b.java:30:56: compiler.err.not.def.access.class.intf.cant.access: m, Outer.Inner\nT5003235b.java:31:56: compiler.err.not.def.access.class.intf.cant.access: n, Outer.Inner\n4 errors\n");
        fixture("T5003235b.java",
                "\n\n\n\n\n\n\n\nclass Outer {\n    public Inner inner;\n\n    public void create() {\n        inner = new Inner();\n    }\n\n    private class Inner {\n        int k = 100;\n        protected int l = 100;\n        public int m = 100;\n        protected int n = 100;\n    }\n}\n\nclass Access {\n    public static void meth() {\n        Outer outer = new Outer();\n        outer.create();\n        System.out.println(\"Value of k: \" + outer.inner.k);\n        System.out.println(\"Value of l: \" + outer.inner.l);\n        System.out.println(\"Value of m: \" + outer.inner.m);\n        System.out.println(\"Value of n: \" + outer.inner.n);\n    }\n}\n");
        checkCompile(true, "T5003235b.out", "-XDrawDiagnostics", "T5003235b.java");
    }
}
