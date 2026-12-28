// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/PrimitiveInstanceOfErrors.java
class Compilea489641a94d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("PrimitiveInstanceOfErrors.out",
                "PrimitiveInstanceOfErrors.java:13:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Long, int)\nPrimitiveInstanceOfErrors.java:13:55: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Long, int)\nPrimitiveInstanceOfErrors.java:17:16: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: T, byte)\nPrimitiveInstanceOfErrors.java:24:24: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.Double)\nPrimitiveInstanceOfErrors.java:25:24: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: int, java.lang.Short)\n- compiler.note.preview.filename: PrimitiveInstanceOfErrors.java, DEFAULT\n- compiler.note.preview.recompile\n5 errors");
        fixture("PrimitiveInstanceOfErrors.java",
                "\n\n\n\n\n\n\npublic class PrimitiveInstanceOfErrors {\n    public static boolean unboxingAndNarrowingPrimitiveNotAllowedPerCastingConversion() {\n        Long l_within_int_range = 42L;\n        Long l_outside_int_range = 999999999999999999L;\n\n        return l_within_int_range instanceof int && !(l_outside_int_range instanceof int);\n    }\n\n    public static <T extends Integer> boolean wideningReferenceConversionUnboxingAndNarrowingPrimitive(T i) {\n        return i instanceof byte;\n    }\n\n    public static void boxingConversionsBetweenIncompatibleTypes() {\n        int i = 42;\n\n        boolean ret1 = i instanceof Integer; // (Integer) i // OK and true\n        boolean ret2 = i instanceof Double;  // error: incompatible types\n        boolean ret3 = i instanceof Short;   // error: incompatible types\n    }\n}\n");
        checkCompile(true, "PrimitiveInstanceOfErrors.out", "--enable-preview", "--source", "${jdk.version}", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "PrimitiveInstanceOfErrors.java");
    }
}
