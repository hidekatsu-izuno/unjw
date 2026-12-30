import java.io.ByteArrayOutputStream;
import java.io.ObjectOutputStream;
import java.io.ObjectStreamClass;
import java.io.Serializable;

public class DefinedDescriptorStateProbe extends ClassLoader {
    public static class Reader implements Serializable {
        private static final long serialVersionUID = 42L;
        int value;

        public static byte[] serialize() throws Exception {
            var output = new ByteArrayOutputStream();
            var instance = new Reader();
            instance.value = 123456;
            try (var objects = new ObjectOutputStream(output)) {
                objects.writeObject(Reader.class);
                objects.writeObject(instance);
                objects.writeObject(instance);
            }
            return output.toByteArray();
        }

        public static ObjectStreamClass[] values() {
            return new ObjectStreamClass[] {
                ObjectStreamClass.lookup(String.class),
                ObjectStreamClass.lookupAny(int.class),
                ObjectStreamClass.lookup(int[].class),
                ObjectStreamClass.lookupAny(DefinedDescriptorStateProbe.class),
                ObjectStreamClass.lookup(Class.class),
                ObjectStreamClass.lookup(Reader.class)
            };
        }
    }

    private ObjectStreamClass[] read() throws Exception {
        try (var input = getResourceAsStream("Reader.bin")) {
            var bytes = input.readAllBytes();
            var reader = defineClass("DefinedDescriptorStateProbe$Reader", bytes, 0, bytes.length);
            var result = (ObjectStreamClass[]) reader.getMethod("values").invoke(null);
            if (result[5].forClass() != reader || result[3].forClass() != DefinedDescriptorStateProbe.class)
                throw new AssertionError("wrong defining class");
            var bytesOut = (byte[]) reader.getMethod("serialize").invoke(null);
            System.out.println(java.util.Arrays.toString(bytesOut));
            return result;
        }
    }

    public static void main(String[] args) throws Exception {
        var first = new DefinedDescriptorStateProbe().read();
        var second = new DefinedDescriptorStateProbe().read();
        ObjectStreamClass[] main = {
            ObjectStreamClass.lookupAny(String.class),
            ObjectStreamClass.lookupAny(int.class),
            ObjectStreamClass.lookupAny(int[].class),
            ObjectStreamClass.lookupAny(DefinedDescriptorStateProbe.class),
            ObjectStreamClass.lookupAny(Class.class)
        };
        if (ObjectStreamClass.lookup(int.class) != null
                || ObjectStreamClass.lookup(DefinedDescriptorStateProbe.class) != null) {
            throw new AssertionError("lookupAny must not override serializability");
        }
        for (int i = 0; i < first.length; i++) {
            System.out.println(first[i].getName() + " " + (first[i] == second[i]) + " "
                + (i < main.length && first[i] == main[i]) + " " + first[i].getSerialVersionUID()
                + " " + first[i].getFields().length);
        }
    }
}
