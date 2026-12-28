import java.lang.management.MemoryNotificationInfo;
import java.lang.management.MemoryUsage;
import javax.management.openmbean.*;

public class MemoryCompositeProbe {
    static CompositeData usage(OpenType<?> kind, Object used) throws Exception {
        String[] names = {"max", "extra", "used", "committed", "init"};
        OpenType<?>[] types = {SimpleType.LONG, SimpleType.STRING, kind, SimpleType.LONG, SimpleType.LONG};
        CompositeType type = new CompositeType("sample", "sample", names, names, types);
        return new CompositeDataSupport(type, names, new Object[]{50L, "extra", used, 20L, -1L});
    }

    static void notification(CompositeData sample, String pool, boolean omit) throws Exception {
        String[] names = {"count", "usage", "poolName"};
        OpenType<?>[] types = {SimpleType.LONG, sample.getCompositeType(), SimpleType.STRING};
        CompositeType type = new CompositeType("event", "event", names, names, types);
        CompositeData event = new CompositeDataSupport(type, names,
                new Object[]{4294967300L, omit ? null : sample, pool});
        try {
            MemoryNotificationInfo info = MemoryNotificationInfo.from(event);
            System.out.println(info.getPoolName() + "/" + info.getCount() + "/" +
                    (info.getUsage() == null ? "null" : info.getUsage().getUsed()));
        } catch (IllegalArgumentException ex) {
            System.out.println(ex.getMessage());
        }
    }

    public static void main(String[] args) throws Exception {
        System.out.println(MemoryUsage.from(null) == null && MemoryNotificationInfo.from(null) == null);
        CompositeData sample = usage(SimpleType.LONG, 23L);
        MemoryUsage stats = MemoryUsage.from(sample);
        System.out.println(stats.getInit() + "/" + stats.getUsed() + "/" +
                stats.getCommitted() + "/" + stats.getMax());
        MemoryNotificationInfo info = new MemoryNotificationInfo("direct", stats, -1L);
        System.out.println(info.getPoolName() + "/" + info.getCount() + "/" + (info.getUsage() == stats));
        for (int i = 0; i < 2; i++) {
            try {
                new MemoryNotificationInfo(i == 0 ? null : "test", null, 1);
            } catch (NullPointerException ex) {
                System.out.println(ex.getMessage());
            }
        }
        notification(sample, "heap", false);
        notification(sample, null, false);
        notification(sample, "missing", true);
        CompositeData invalid = usage(SimpleType.INTEGER, 7);
        notification(invalid, "bad", false);
        try {
            MemoryUsage.from(invalid);
        } catch (IllegalArgumentException ex) {
            System.out.println(ex.getMessage());
        }
        try {
            MemoryUsage.from(usage(SimpleType.LONG, null));
        } catch (NullPointerException | IllegalArgumentException ex) {
            // JDK-8366663. MemoryUsageNullProbe checks the exact exception on unjw.
            System.out.println("null number");
        }
        for (String name : new String[]{"MEMORY_THRESHOLD_EXCEEDED", "MEMORY_COLLECTION_THRESHOLD_EXCEEDED"}) {
            System.out.println(MemoryNotificationInfo.class.getField(name).get(null));
        }
    }
}
