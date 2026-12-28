// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/Reifiable.java
class Compile648f0d0db655Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("Reifiable.out",
                "Reifiable.java:10:16: compiler.err.instanceof.reifiable.not.safe: java.lang.Object, Reifiable.ListImpl<Reifiable>\nReifiable.java:12:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: Reifiable.List<java.lang.String>, Reifiable.ListImpl<Reifiable>)\nReifiable.java:13:39: compiler.err.not.within.bounds: java.lang.String, T\nReifiable.java:14:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: Reifiable.List<Reifiable>, Reifiable.Unrelated<Reifiable>)\n4 errors\n");
        fixture("Reifiable.java",
                "\n\n\n\n\n\n\npublic class Reifiable implements ReifiableI {\n    private static boolean test(Object o, List<Reifiable> l1, List<String> l2) {\n        return o instanceof ListImpl<Reifiable> li1 &&\n               l1 instanceof ListImpl<Reifiable> li2 &&\n               l2 instanceof ListImpl<Reifiable> li3 &&\n               l2 instanceof ListImpl<String> li4 &&\n               l1 instanceof Unrelated<Reifiable> li5;\n    }\n\n    public class List<T> {}\n    public class ListImpl<T extends ReifiableI> extends List<T> {}\n    public class Unrelated<T> {}\n}\n\ninterface ReifiableI {}\n");
        checkCompile(true, "Reifiable.out", "-XDrawDiagnostics", "Reifiable.java");
    }
}
