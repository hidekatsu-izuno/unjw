// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6650759/T6650759m.java
class Compile68659f7e059bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6650759");
        fixture("T6650759m.out",
                "T6650759m.java:20:36: compiler.err.prob.found.req: (compiler.misc.incompatible.bounds: Z, (compiler.misc.upper.bounds: java.lang.Integer,java.lang.Object), (compiler.misc.lower.bounds: java.lang.String))\n1 error\n");
        fixture("T6650759m.java",
                "\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6650759m {\n    <Z> List<? super Z> m(List<? extends List<? super Z>> ls) {\n        return ls.get(0);\n    }\n\n    void test() {\n        ArrayList<ArrayList<Integer>> lli = new ArrayList<ArrayList<Integer>>();\n        ArrayList<Integer> li = new ArrayList<Integer>();\n        li.add(2);\n        lli.add(li);\n        List<? super String> ls = m(lli); //here\n        ls.add(\"crash\");\n        Integer i = li.get(1);\n    }\n}\n");
        checkCompile(true, "T6650759m.out", "T6650759m.java", "-XDrawDiagnostics");
    }
}
