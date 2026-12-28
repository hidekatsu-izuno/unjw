// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6722234/T6722234d.java
class Compile41e816b97b68Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6722234");
        fixture("T6722234d_1.out",
                "T6722234d.java:18:20: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: T6722234d.A,java.lang.Object), (compiler.misc.lower.bounds: T6722234d.B,T6722234d.A))\n- compiler.misc.where.description.typevar: Z,{(compiler.misc.where.typevar: Z, java.lang.Object, kindname.method, <Z>m(Z,Z))}\n1 error\n");
        fixture("T6722234d.java",
                "\n\n\n\n\n\n\n\n\nclass T6722234d {\n    interface I1 {}\n    interface I2 {}\n    class A implements I1, I2 {}\n    class B implements I1, I2 {}\n    class Test {\n        <Z> Z m(Z z1, Z z2) { return null; }\n        void main(){\n            A a = m(new A(), new B());\n        }\n    }\n}\n");
        fixture("T6722234d_2.out",
                "T6722234d.java:18:20: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: T6722234d.A,Object), (compiler.misc.lower.bounds: T6722234d.B,T6722234d.A))\n- compiler.misc.where.description.typevar: Z,{(compiler.misc.where.typevar: Z, Object, kindname.method, <Z>m(Z,Z))}\n1 error\n");
        checkCompile(true, "T6722234d_1.out", "-XDrawDiagnostics", "--diags=formatterOptions=where", "T6722234d.java");
        checkCompile(true, "T6722234d_2.out", "-XDrawDiagnostics", "--diags=formatterOptions=where,simpleNames", "T6722234d.java");
    }
}
