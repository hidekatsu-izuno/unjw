// OpenJDK 25 compiler fixture: test/langtools/tools/javac/sealed/erroneous_hierarchy/CyclicHierarchyTest.java
class Compilea6be6a457c13Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/sealed/erroneous_hierarchy");
        fixture("CyclicHierarchyTest.out",
                "CyclicHierarchyTest.java:9:37: compiler.err.invalid.permits.clause: (compiler.misc.doesnt.implement.sealed: kindname.class, CyclicHierarchyTest.Add)\nCyclicHierarchyTest.java:11:55: compiler.err.invalid.permits.clause: (compiler.misc.must.not.be.same.class)\n2 errors\n");
        fixture("CyclicHierarchyTest.java",
                "\n\n\n\n\n\n\nclass CyclicHierarchyTest {\n    sealed interface Action permits Add {}\n    sealed interface MathOp permits Add {}\n    sealed static class Add implements MathOp permits Add {}\n}\n");
        checkCompile(true, "CyclicHierarchyTest.out", "-XDrawDiagnostics", "CyclicHierarchyTest.java");
    }
}
