import java.io.InputStream;
import java.lang.invoke.*;

public class DefinedInterfaceProbe {
    public interface Linked {
        default int linked() { return 7; }
    }
    public interface Root extends Linked {
        default Object label() { return "root"; }
        default int inherited() { return 11; }
        default int specific() { return 12; }
        static int staticOnly() { return 13; }
        private int privateOnly() { return 14; }
    }
    public interface Left extends Root {}
    public interface Right extends Root {
        default int specific() { return 21; }
        default String label() { return "right"; }
    }
    public interface Diamond extends Left, Right {
        default int direct() { return 31; }
    }
    public static class Body implements Diamond {
        public static Object create() { return new Body(); }
        public int specific() { return 41; }
        public String label() { return "body"; }
        public int direct() { return 42; }
    }

    static byte[] bytes(String name) throws Exception {
        try (InputStream in = DefinedInterfaceProbe.class.getResourceAsStream("/" + name + ".bin")) {
            return in.readAllBytes();
        }
    }

    static void check(MethodHandles.Lookup lookup, Object receiver, Class<?> owner, String name)
            throws Throwable {
        Class<?> type = lookup.lookupClass();
        try {
            MethodHandle h = lookup.findSpecial(owner, name, MethodType.methodType(int.class), type);
            MethodHandleInfo info = lookup.revealDirect(h);
            System.out.println(name + "/" + (int) h.invoke(receiver) + "/"
                + (h.type().parameterType(0) == type) + "/" + info.getReferenceKind()
                + "/" + info.getDeclaringClass().getSimpleName());
        } catch (ReflectiveOperationException error) {
            System.out.println(name + "/" + error.getClass().getName());
        }
    }

    static void exercise(MethodHandles.Lookup lookup, Class<?> diamond, Class<?> root) throws Throwable {
        Class<?> type = lookup.lookupClass();
        Object receiver = type.getMethod("create").invoke(null);
        // Root is reached through both arms. The second copy has the
        // same binary name, but belongs to a different defining loader.
        Class<?> anotherRoot = new ClassLoader(DefinedInterfaceProbe.class.getClassLoader()) {
            Class<?> define(byte[] data) {
                return defineClass(null, data, 0, data.length);
            }
        }.define(bytes("Root"));
        for (Class<?> target : new Class<?>[] {
                diamond, root, Linked.class, anotherRoot, Runnable.class, Object.class}) {
            boolean expected = target != anotherRoot && target != Runnable.class;
            if (target.isAssignableFrom(type) != expected || target.isInstance(receiver) != expected)
                throw new AssertionError(target.getName());
        }
        System.out.println("diamond identity " + type.isHidden());
        check(lookup, receiver, diamond, "direct");
        check(lookup, receiver, diamond, "specific");
        check(lookup, receiver, diamond, "inherited");
        check(lookup, receiver, diamond, "linked");
        check(lookup, receiver, type, "inherited");
        check(lookup, receiver, type, "linked");
        check(lookup, receiver, diamond, "staticOnly");
        check(lookup, receiver, diamond, "privateOnly");
        check(lookup, receiver, root, "specific");
        // The synthetic bridge and its target differ only in return type.
        for (Class<?> result : new Class<?>[] {String.class, Object.class}) {
            MethodHandle h = lookup.findSpecial(diamond, "label", MethodType.methodType(result), type);
            MethodHandleInfo info = lookup.revealDirect(h);
            System.out.println(result.getName() + "/" + (Object) h.invoke(receiver)
                + "/" + (info.getModifiers() & 0x40) + "/" + info.getDeclaringClass().getSimpleName());
        }
    }

    public static void main(String[] args) throws Throwable {
        MethodHandles.Lookup lookup = MethodHandles.lookup();
        Class<?> root = lookup.defineClass(bytes("Root"));
        lookup.defineClass(bytes("Left"));
        lookup.defineClass(bytes("Right"));
        Class<?> diamond = lookup.defineClass(bytes("Diamond"));
        byte[] body = bytes("Body");
        exercise(lookup.defineHiddenClass(body, true), diamond, root);
        exercise(MethodHandles.privateLookupIn(lookup.defineClass(body), lookup), diamond, root);
    }
}
