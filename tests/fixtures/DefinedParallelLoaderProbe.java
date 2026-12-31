import java.io.ByteArrayOutputStream;
import java.io.InputStream;

public class DefinedParallelLoaderProbe extends ClassLoader {
    public static class Parent extends ClassLoader {
        static final boolean REGISTERED = registerAsParallelCapable();
        public Object lock(String name) { return getClassLoadingLock(name); }
    }

    public static class Child extends Parent {
        public static Parent create(boolean register) {
            if (register) System.out.println("registered " + registerAsParallelCapable());
            return new Child();
        }
    }

    private Parent load(boolean register) throws Exception {
        try (InputStream in = getResourceAsStream("Child.bin")) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buf = new byte[4096];
            int n;
            while ((n = in.read(buf)) != -1) bytes.write(buf, 0, n);
            Class<?> child = defineClass(null, bytes.toByteArray(), 0, bytes.size());
            return (Parent)child.getMethod("create", boolean.class).invoke(null, register);
        }
    }

    public static void main(String[] args) throws Exception {
        System.out.println("parent " + Parent.REGISTERED);
        // The second definition has the same binary name but its own registration.
        for (boolean register : new boolean[] {true, false}) {
            Parent child = new DefinedParallelLoaderProbe().load(register);
            Object first = child.lock("A");
            System.out.println(first != child);
            System.out.println(first == child.lock("A"));
            System.out.println(first != child.lock("B"));
        }
    }
}
