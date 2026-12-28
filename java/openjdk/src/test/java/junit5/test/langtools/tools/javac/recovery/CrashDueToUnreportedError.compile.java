// OpenJDK 25 compiler fixture: test/langtools/tools/javac/recovery/CrashDueToUnreportedError.java
class Compile7d9ff5158597Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/recovery");
        fixture("CrashDueToUnreportedError.out",
                "CrashDueToUnreportedError.java:14:43: compiler.err.prob.found.req: (compiler.misc.infer.no.conforming.assignment.exists: E,compiler.misc.type.captureof: 1, ? extends CrashDueToUnreportedError.Entity<Root>,Root, (compiler.misc.inconvertible.types: java.util.List<compiler.misc.type.captureof: 2, ? extends CrashDueToUnreportedError.Entity<Root>>, java.util.List<? extends CrashDueToUnreportedError.Entity<java.lang.Object>>))\n1 error\n");
        fixture("CrashDueToUnreportedError.java",
                "\n\n\n\n\n\n\nimport java.util.List;\n\npublic class CrashDueToUnreportedError {\n    class Builder {\n        private Builder(Person person, String unused) {}\n        public Builder withTypes(Entity<String> entities) {\n            return new Builder(Person.make(Entity.combineAll(entities)));\n        }\n    }\n\n    interface Person {\n        static <E> Person make(List<? extends Entity<E>> eventSubtypes) {\n            return null;\n        }\n    }\n\n    class Entity<E> {\n        public static <Root> List<? extends Entity<Root>> combineAll(Entity<Root> subtypes) {\n            return null;\n        }\n    }\n}\n");
        checkCompile(true, "CrashDueToUnreportedError.out", "-XDrawDiagnostics", "CrashDueToUnreportedError.java");
    }
}
