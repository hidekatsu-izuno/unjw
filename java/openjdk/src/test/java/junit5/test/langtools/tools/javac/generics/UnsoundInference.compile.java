// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/UnsoundInference.java
class Compiled41cabfd66dfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("UnsoundInference.out",
                "UnsoundInference.java:18:9: compiler.err.cant.apply.symbol: kindname.method, transferBug, Var[],java.util.Collection<Var>, java.lang.Object[],java.util.ArrayList<java.lang.String>, kindname.class, UnsoundInference, (compiler.misc.incompatible.bounds: Var, (compiler.misc.eq.bounds: java.lang.String), (compiler.misc.lower.bounds: java.lang.Object))\n1 error\n");
        fixture("UnsoundInference.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.ArrayList;\nimport java.util.Collection;\n\npublic class UnsoundInference {\n\n    public static void meth() {\n        Object[] objArray = {new Object()};\n        ArrayList<String> strList = new ArrayList<String>();\n        transferBug(objArray, strList);\n        String str = strList.get(0);\n    }\n\n    public static <Var> void transferBug(Var[] from, Collection<Var> to) {\n        to.add(from[0]);\n    }\n}\n");
        checkCompile(true, "UnsoundInference.out", "-XDrawDiagnostics", "UnsoundInference.java");
    }
}
