import java.io.*;
import java.util.Properties;
import java.util.logging.*;
import javax.xml.datatype.*;

public class OpenJdkXmlOutputProbe {
    static int failures;

    static void check(int id, boolean ok) {
        if (!ok) failures++;
        System.out.println("JDK-" + id + (ok ? " PASS" : " FAIL"));
    }

    static boolean rejected(String key, String value, String comment) {
        Properties p = new Properties();
        p.setProperty(key, value);
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try {
            p.storeToXML(bytes, comment);
            return false;
        } catch (IOException expected) {
            return bytes.size() == 0;
        }
    }

    static boolean roundTrip() throws IOException {
        Properties p = new Properties();
        p.setProperty("key\t", "a\n😀<&");
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        p.storeToXML(bytes, "ok", "US-ASCII");
        Properties read = new Properties();
        read.loadFromXML(new ByteArrayInputStream(bytes.toByteArray()));
        return p.equals(read);
    }

    public static void main(String[] args) throws Exception {
        check(5102290, rejected("x", "a\fb", null) && rejected("k\0", "v", null)
                && rejected("k", "v", "\ufffe") && rejected("k", "\ud800", null)
                && roundTrip());

        LogRecord record = new LogRecord(Level.INFO, "a\fb\0c\uffff\ud800!😀\t\n<&>");
        record.setLoggerName("test\u001f");
        String xml = new XMLFormatter().format(record);
        check(4742399, xml.contains("<message>a\ufffdb\ufffdc\ufffd\ufffd!😀\t\n&lt;&amp;&gt;</message>")
                && xml.contains("<logger>test\ufffd</logger>"));

        DatatypeFactory factory = DatatypeFactory.newInstance();
        Duration year = factory.newDurationYearMonth("P1Y");
        Duration time = factory.newDurationDayTime("PT2S");
        check(8264876, DatatypeConstants.DURATION_YEARMONTH.equals(year.getXMLSchemaType())
                && !year.isSet(DatatypeConstants.MONTHS) && year.toString().equals("P1Y")
                && DatatypeConstants.DURATION_DAYTIME.equals(time.getXMLSchemaType())
                && !time.isSet(DatatypeConstants.DAYS) && time.toString().equals("PT2S")
                && DatatypeConstants.DURATION.equals(
                        factory.newDuration("P1Y2M3DT4H5M6S").getXMLSchemaType()));
        if (failures != 0) throw new AssertionError(failures);
    }
}
