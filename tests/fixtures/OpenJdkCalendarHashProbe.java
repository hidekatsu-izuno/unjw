import java.util.HashSet;
import javax.xml.datatype.DatatypeConstants;
import javax.xml.datatype.DatatypeFactory;
import javax.xml.datatype.XMLGregorianCalendar;

public class OpenJdkCalendarHashProbe {
    static void check(XMLGregorianCalendar a, XMLGregorianCalendar b) {
        if (!a.equals(b) || !b.equals(a) || a.hashCode() != b.hashCode())
            throw new AssertionError(a + " / " + b);
        HashSet<XMLGregorianCalendar> keys = new HashSet<>();
        keys.add(a);
        if (!keys.contains(b) || keys.add(b)) throw new AssertionError("HashSet");
    }

    public static void main(String[] args) throws Exception {
        DatatypeFactory factory = DatatypeFactory.newInstance();
        XMLGregorianCalendar a = factory.newXMLGregorianCalendar("2008-04-28T24:00:00");
        XMLGregorianCalendar b = factory.newXMLGregorianCalendar("2008-04-29T00:00:00.000");
        a.setMillisecond(DatatypeConstants.FIELD_UNDEFINED);
        check(a, b);
        if (a.getMillisecond() != DatatypeConstants.FIELD_UNDEFINED || b.getMillisecond() != 0)
            throw new AssertionError("changed milliseconds");
        b.setMillisecond(1);
        if (a.equals(b)) throw new AssertionError("nonzero milliseconds");
        check(factory.newXMLGregorianCalendar("2024-01-01T01:00:00+01:00"),
                factory.newXMLGregorianCalendar("2024-01-01T00:00:00.0Z"));
        check(factory.newXMLGregorianCalendar("12:30:00"),
                factory.newXMLGregorianCalendar("12:30:00.000000"));
        System.out.println("JDK-8392965 PASS");
    }
}
