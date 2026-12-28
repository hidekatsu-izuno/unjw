// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rawOverride/7157798/Test4.java
class Compilef645b9cd7d50Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rawOverride/7157798");
        fixture("Test4.out",
                "Test4.java:15:1: compiler.err.name.clash.same.erasure.no.override: m, java.util.Set<java.lang.String>, B, m, java.util.Set<java.lang.Integer>, A\nTest4.java:17:1: compiler.err.name.clash.same.erasure.no.override: m, java.util.Set<?>, C, m, java.util.Set<java.lang.Integer>, A\nTest4.java:23:1: compiler.err.name.clash.same.erasure.no.override: m, java.util.Set<java.lang.Number>, D, m, java.util.Set<java.lang.Integer>, A\nTest4.java:25:1: compiler.err.name.clash.same.erasure.no.override: m, java.util.Set<T>, D, m, java.util.Set<?>, C\nTest4.java:29:1: compiler.err.name.clash.same.erasure.no.override: m, java.util.Set<T>, E, m, java.util.Set<T>, D\n5 errors\n");
        fixture("Test4.java",
                "\n\n\n\n\n\n\nimport java.util.Set;\nimport java.util.HashSet;\n\ninterface A { void m(Set<Integer> s); }\ninterface B { void m(Set<String> s); }\ninterface C { void m(Set<?> s); }\n\ninterface AB extends A, B {} //error\n\ninterface AC extends A, C {} //error\n\ninterface D<T> { void m(Set<T> s); }\n\ninterface AD extends A, D<Integer> {} //OK\n\ninterface AD2 extends A, D<Number> {} //error\n\ninterface CD<T> extends C, D<T> {} //error\n\ninterface E { <T> void m(Set<T> s); }\n\ninterface DE<T> extends D<T>, E {} //error\n");
        checkCompile(true, "Test4.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "Test4.java");
    }
}
