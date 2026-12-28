import java.lang.invoke.*;

public class CoreLibraryHandleProbe {
    interface Marker {}
    static class Valid implements Marker {
        public String toString() { return "valid"; }
    }
    public static void main(String[] args) throws Throwable {
        MethodHandles.Lookup lookup = MethodHandles.lookup();
        MethodHandle method = lookup.findVirtual(Marker.class, "toString", MethodType.methodType(String.class));
        MethodHandle adapted = MethodHandles.explicitCastArguments(method, MethodType.methodType(String.class, Object.class));
        if (!"valid".equals((String) adapted.invokeExact((Object) new Valid()))) throw new AssertionError();
        try {
            String value = (String) adapted.invokeExact((Object) "plain");
            throw new AssertionError(value);
        } catch (ClassCastException expected) {}

        MethodType type = MethodType.methodType(void.class);
        MethodHandle inherited = lookup.findStatic(access.B.class, "hello", type);
        inherited.invokeExact();
        MethodHandleInfo info = lookup.revealDirect(inherited);
        if (!info.getDeclaringClass().getName().equals("access.A")) throw new AssertionError("declaration");
        CallSite site = LambdaMetafactory.metafactory(lookup, "run", MethodType.methodType(Runnable.class),
                type, inherited, type);
        ((Runnable) site.getTarget().invokeExact()).run();
        if (access.B.count() != 2) throw new AssertionError("static invocations");
    }
}
