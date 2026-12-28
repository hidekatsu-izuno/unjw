// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/7188968/T7188968.java
class Compile5877b82b7ba8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/7188968");
        fixture("T7188968.out",
                "T7188968.java:20:20: compiler.err.cant.resolve.location: kindname.variable, unknown, , , (compiler.misc.location: kindname.class, T7188968, null)\nT7188968.java:20:9: compiler.warn.unchecked.call.mbr.of.raw.type: T7188968.Foo(java.util.List<X>,java.lang.Object), T7188968.Foo\nT7188968.java:21:20: compiler.err.cant.resolve.location: kindname.variable, unknown, , , (compiler.misc.location: kindname.class, T7188968, null)\nT7188968.java:21:29: compiler.warn.unchecked.call.mbr.of.raw.type: T7188968.Foo(java.util.List<X>,java.lang.Object), T7188968.Foo\nT7188968.java:22:22: compiler.err.cant.resolve.location: kindname.variable, unknown, , , (compiler.misc.location: kindname.class, T7188968, null)\nT7188968.java:22:9: compiler.warn.unchecked.meth.invocation.applied: kindname.constructor, <init>, java.util.List<X>,java.lang.Object, java.util.List,unknown, kindname.class, T7188968.Foo\nT7188968.java:22:19: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.List, java.util.List<X>\nT7188968.java:23:24: compiler.err.cant.resolve.location: kindname.variable, unknown, , , (compiler.misc.location: kindname.class, T7188968, null)\nT7188968.java:23:20: compiler.warn.unchecked.meth.invocation.applied: kindname.method, makeFoo, java.util.List<Z>,java.lang.Object, java.util.List,unknown, kindname.class, T7188968.Foo\nT7188968.java:23:21: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.List, java.util.List<Z>\n4 errors\n6 warnings\n");
        fixture("T7188968.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T7188968 {\n\n    static class Foo<X> {\n        Foo(List<X> ls, Object o) { }\n        static <Z> Foo<Z> makeFoo(List<Z> lz, Object o) { return null; }\n    }\n\n    void test(List l) {\n        new Foo(l, unknown);\n        new Foo(l, unknown) { };\n        new Foo<>(l, unknown);\n        Foo.makeFoo(l, unknown);\n    }\n}\n");
        checkCompile(true, "T7188968.out", "-Xlint:unchecked", "-XDrawDiagnostics", "T7188968.java");
    }
}
