// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/UncheckedConstructor.java
class Compile1dc335d233a3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("UncheckedConstructor.java",
                "\n\n\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass G3 {\n\n    G3(Enumeration<Object> e) { }\n\n    static void g() {\n        new G3(new Enumeration() {\n                public boolean hasMoreElements() { return false; }\n                public Object nextElement() { return null; }\n            });\n    }\n\n}\n");
        fixture("UncheckedConstructor.out",
                "UncheckedConstructor.java:18:9: compiler.warn.unchecked.meth.invocation.applied: kindname.constructor, <init>, java.util.Enumeration<java.lang.Object>, compiler.misc.anonymous.class: java.util.Enumeration, kindname.class, G3\nUncheckedConstructor.java:18:16: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), compiler.misc.anonymous.class: java.util.Enumeration, java.util.Enumeration<java.lang.Object>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        checkCompile(false, null, "-Werror", "UncheckedConstructor.java");
        checkCompile(true, "UncheckedConstructor.out", "-XDrawDiagnostics", "-Werror", "-Xlint:unchecked", "UncheckedConstructor.java");
    }
}
