import java.lang.management.MemoryUsage;
import javax.management.openmbean.*;

public class MemoryUsageNullProbe {
    public static void main(String[] args) throws Exception {
        String[] names = {"committed", "init", "max", "used"};
        OpenType<?> number = SimpleType.LONG;
        CompositeType type = new CompositeType("usage", "usage", names, names,
                new OpenType<?>[]{number, number, number, number});
        if (MemoryUsage.from(null) != null) throw new AssertionError();
        for (int i = 0; i < names.length; i++) {
            Long[] values = {4096L, 1024L, 10240L, 2048L};
            if (MemoryUsage.from(new CompositeDataSupport(type, names, values)).getUsed() != 2048L)
                throw new AssertionError();
            values[i] = null;
            CompositeData data = new CompositeDataSupport(type, names, values);
            try {
                MemoryUsage.from(data);
                throw new AssertionError(names[i]);
            } catch (IllegalArgumentException expected) {
                // Required attributes must have a Long value.
            }
        }
    }
}
