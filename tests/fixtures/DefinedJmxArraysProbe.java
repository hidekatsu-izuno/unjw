import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import javax.management.MBeanConstructorInfo;
import javax.management.MBeanNotificationInfo;
import javax.management.MBeanOperationInfo;
import javax.management.MBeanParameterInfo;
import javax.management.NotificationBroadcasterSupport;

public class DefinedJmxArraysProbe extends ClassLoader {
    public static class Reader {
        public static Object[] values() {
            return new Object[] {
                new MBeanConstructorInfo("C", "", null).getSignature(),
                new MBeanNotificationInfo(new String[0], "N", "").getNotifTypes(),
                new NotificationBroadcasterSupport((MBeanNotificationInfo[]) null).getNotificationInfo()
            };
        }
    }

    private Object[] read() throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (InputStream in = getResourceAsStream("Reader.bin")) {
            byte[] block = new byte[1024];
            for (int n; (n = in.read(block)) != -1;) bytes.write(block, 0, n);
        }
        Class<?> type = defineClass("DefinedJmxArraysProbe$Reader", bytes.toByteArray(), 0, bytes.size());
        return (Object[]) type.getMethod("values").invoke(null);
    }

    public static void main(String[] args) throws Exception {
        Object[] first = new DefinedJmxArraysProbe().read();
        MBeanParameterInfo[] params = new MBeanParameterInfo[0];
        MBeanParameterInfo[] signature = new MBeanOperationInfo("run", "", params, "void", 0).getSignature();
        Object[] local = {
            signature,
            new MBeanNotificationInfo(null, "N", "").getNotifTypes(),
            new NotificationBroadcasterSupport((MBeanNotificationInfo[]) null).getNotificationInfo()
        };
        Object[] second = new DefinedJmxArraysProbe().read();
        for (int i = 0; i < local.length; i++) {
            System.out.println(i + " " + (first[i] == local[i]) + " " + (first[i] == second[i]));
        }
        System.out.println(signature == new MBeanConstructorInfo("C", "", null).getSignature());
        System.out.println(signature == params);
        MBeanNotificationInfo[] supplied = new MBeanNotificationInfo[0];
        MBeanNotificationInfo[] copy = new NotificationBroadcasterSupport(supplied).getNotificationInfo();
        System.out.println((copy == supplied) + " " + (copy == local[2]));
        MBeanParameterInfo[] one = {new MBeanParameterInfo("x", "int", "")};
        MBeanOperationInfo op = new MBeanOperationInfo("run", "", one, "void", 0);
        System.out.println((op.getSignature() == op.getSignature()) + " " + (op.getSignature()[0] == one[0]));
    }
}
