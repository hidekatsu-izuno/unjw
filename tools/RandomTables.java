// Export the OpenJDK Ziggurat constants for java.util.random.RandomGenerator.
// java --add-opens java.base/jdk.internal.util.random=ALL-UNNAMED tools/RandomTables.java > src/runtime_data/random-layers.bin
import java.io.DataOutputStream;
import java.lang.reflect.Field;

public class RandomTables {
    static Object read(String name) throws Exception {
        Class<?> tables = Class.forName("jdk.internal.util.random.RandomSupport$DoubleZigguratTables");
        Field field = tables.getDeclaredField(name);
        field.setAccessible(true);
        return field.get(null);
    }

    public static void main(String[] args) throws Exception {
        DataOutputStream output = new DataOutputStream(System.out);
        for (String prefix : new String[]{"normal", "exponential"}) {
            for (String axis : new String[]{"X", "Y"}) {
                double[] values = (double[]) read(prefix + axis);
                for (int i = 0; i < 256; i++) output.writeDouble(i < values.length ? values[i] : 0);
            }
            for (long v : (long[]) read(prefix + "AliasThreshold")) output.writeLong(v);
            output.write((byte[]) read(prefix + "AliasMap"));
        }
        output.flush();
    }
}
