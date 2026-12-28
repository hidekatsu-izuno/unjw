// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/ReifiableOld.java
class Compile101b3217f325Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("ReifiableOld-old.out",
                "ReifiableOld.java:11:18: compiler.err.feature.not.supported.in.source.plural: (compiler.misc.feature.reifiable.types.instanceof), 15, 16\nReifiableOld.java:13:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: ReifiableOld.List<java.lang.String>, ReifiableOld.ListImpl<ReifiableOld>)\nReifiableOld.java:14:39: compiler.err.not.within.bounds: java.lang.String, T\nReifiableOld.java:15:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: ReifiableOld.List<ReifiableOld>, ReifiableOld.Unrelated<ReifiableOld>)\n4 errors\n");
        fixture("ReifiableOld.java",
                "\n\n\n\n\n\n\n\npublic class ReifiableOld implements ReifiableOldI {\n    private static boolean test(Object o, List<ReifiableOld> l1, List<String> l2) {\n        return o instanceof ListImpl<ReifiableOld> &&\n               l1 instanceof ListImpl<ReifiableOld> &&\n               l2 instanceof ListImpl<ReifiableOld> &&\n               l2 instanceof ListImpl<String> &&\n               l1 instanceof Unrelated<ReifiableOld>;\n    }\n\n    public class List<T> {}\n    public class ListImpl<T extends ReifiableOldI> extends List<T> {}\n    public class Unrelated<T> {}\n}\n\ninterface ReifiableOldI {}\n");
        fixture("ReifiableOld.out",
                "ReifiableOld.java:11:16: compiler.err.instanceof.reifiable.not.safe: java.lang.Object, ReifiableOld.ListImpl<ReifiableOld>\nReifiableOld.java:13:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: ReifiableOld.List<java.lang.String>, ReifiableOld.ListImpl<ReifiableOld>)\nReifiableOld.java:14:39: compiler.err.not.within.bounds: java.lang.String, T\nReifiableOld.java:15:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: ReifiableOld.List<ReifiableOld>, ReifiableOld.Unrelated<ReifiableOld>)\n4 errors\n");
        checkCompile(true, "ReifiableOld-old.out", "--release", "15", "-XDrawDiagnostics", "ReifiableOld.java");
        checkCompile(true, "ReifiableOld.out", "-XDrawDiagnostics", "ReifiableOld.java");
    }
}
