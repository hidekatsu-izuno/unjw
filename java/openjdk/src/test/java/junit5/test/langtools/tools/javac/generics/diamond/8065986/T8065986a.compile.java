// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/8065986/T8065986a.java
class Compileabd48058c32bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/8065986");
        fixture("T8065986a.out",
                "T8065986a.java:13:25: compiler.err.cant.apply.diamond.1: java.lang.Object, (compiler.misc.diamond.non.generic: java.lang.Object)\nT8065986a.java:17:9: compiler.err.cant.apply.symbol: kindname.constructor, Object, compiler.misc.no.args, java.util.ArrayList<java.lang.Object>, kindname.class, java.lang.Object, (compiler.misc.arg.length.mismatch)\nT8065986a.java:21:9: compiler.err.cant.apply.symbol: kindname.constructor, Object, compiler.misc.no.args, @15, kindname.class, java.lang.Object, (compiler.misc.arg.length.mismatch)\nT8065986a.java:25:9: compiler.err.cant.apply.symbol: kindname.constructor, Object, compiler.misc.no.args, @15, kindname.class, java.lang.Object, (compiler.misc.arg.length.mismatch)\nT8065986a.java:29:9: compiler.err.cant.apply.symbol: kindname.constructor, Object, compiler.misc.no.args, @20, kindname.class, java.lang.Object, (compiler.misc.arg.length.mismatch)\n5 errors\n");
        fixture("T8065986a.java",
                "\n\n\n\n\n\n\n\nimport java.util.ArrayList;\n\nclass T8065986a {\n    T8065986a() {\n        super(new Object<>());\n    }\n\n    T8065986a(boolean b) {\n        super(new ArrayList<>());\n    }\n\n    T8065986a(boolean b1, boolean b2) {\n        super(()->{});\n    }\n\n    T8065986a(boolean b1, boolean b2, boolean b3) {\n        super(T8065986a::m);\n    }\n\n    T8065986a(boolean cond, Object o1, Object o2) {\n        super(cond ? o1 : o2);\n    }\n\n    static void m() { }\n}\n");
        checkCompile(true, "T8065986a.out", "T8065986a.java", "-XDrawDiagnostics");
    }
}
