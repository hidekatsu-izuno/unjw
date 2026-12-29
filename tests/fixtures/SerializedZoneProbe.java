import java.io.*;
import java.time.*;
import java.time.zone.ZoneRulesException;

public class SerializedZoneProbe implements ObjectStreamConstants {
    static ZoneId read(String id, long uid) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (DataOutputStream out = new DataOutputStream(bytes)) {
            out.writeShort(STREAM_MAGIC);
            out.writeShort(STREAM_VERSION);
            out.writeByte(TC_OBJECT);
            out.writeByte(TC_CLASSDESC);
            out.writeUTF("java.time.Ser");
            out.writeLong(uid);
            out.writeByte(SC_EXTERNALIZABLE | SC_BLOCK_DATA);
            out.writeShort(0);
            out.writeByte(TC_ENDBLOCKDATA);
            out.writeByte(TC_NULL);
            out.writeByte(TC_BLOCKDATA);
            out.writeByte(3 + id.length());
            out.writeByte(7);
            out.writeUTF(id);
            out.writeByte(TC_ENDBLOCKDATA);
        }
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            return (ZoneId) in.readObject();
        }
    }

    public static void main(String[] args) throws Exception {
        long uid = -7683839454370182990L;
        for (String id : new String[]{"Europe/Paris", "UTC+01", "GMT-0530", "UT+0", "Z", "+02"}) {
            ZoneId zone = read(id, uid);
            System.out.println(zone.getId() + "/" + zone.equals(ZoneId.of(id)));
        }
        ZoneId unknown = read("Future/Region", uid);
        System.out.println(unknown.normalized().getId());
        for (String id : new String[]{"Europe/London", "GMT+01", "-02:30", "+01:02:03"}) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
                out.writeObject(ZoneId.of(id));
            }
            System.out.println(java.util.Arrays.toString(bytes.toByteArray()));
            try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                System.out.println(in.readObject());
            }
        }
        try {
            unknown.getRules();
            throw new AssertionError();
        } catch (ZoneRulesException expected) {
            System.out.println("missing rules");
        }
        try {
            read("|!?", uid);
            throw new AssertionError();
        } catch (DateTimeException expected) {
            System.out.println("invalid id");
        }
        try {
            read("UTC", uid + 1);
            throw new AssertionError();
        } catch (InvalidClassException expected) {
            System.out.println("invalid uid");
        }
    }
}
