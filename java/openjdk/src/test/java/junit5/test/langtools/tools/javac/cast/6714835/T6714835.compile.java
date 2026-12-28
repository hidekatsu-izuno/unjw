// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6714835/T6714835.java
class Compilebcc11e5dc778Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6714835");
        fixture("T6714835.out",
                "T6714835.java:14:71: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Iterable<compiler.misc.type.captureof: 1, ? extends java.lang.Integer>, java.util.Collection<? super java.lang.Integer>\nT6714835.java:19:73: compiler.warn.prob.found.req: (compiler.misc.unchecked.cast.to.type), java.lang.Iterable<compiler.misc.type.captureof: 1, ? super java.lang.Number>, java.util.Collection<? extends java.lang.Number>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("T6714835.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6714835 {\n    void cast1(Iterable<? extends Integer> x) {\n        Collection<? extends Number> x1 = (Collection<? extends Number>)x; //ok\n        Collection<? super Integer> x2 = (Collection<? super Integer>)x; //warn\n    }\n\n    void cast2(Iterable<? super Number> x) {\n        Collection<? super Integer> x1 = (Collection<? super Integer>)x; //ok\n        Collection<? extends Number> x2 = (Collection<? extends Number>)x; //warn\n    }\n}\n");
        checkCompile(true, "T6714835.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "T6714835.java");
    }
}
