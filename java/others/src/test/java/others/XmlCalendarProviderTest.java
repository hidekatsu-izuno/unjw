// SPDX-License-Identifier: Apache-2.0
package others;

import java.math.*;
import java.util.*;
import javax.xml.datatype.*;
import javax.xml.namespace.QName;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class XmlCalendarProviderTest {
    static class Dates extends DatatypeFactory {
        final DatatypeFactory delegate;
        Dates(DatatypeFactory delegate) { super(); this.delegate = delegate; }
        public Duration newDuration(String lexicalRepresentation) {
            return delegate.newDuration(lexicalRepresentation);
        }
        public Duration newDuration(long durationInMilliSeconds) {
            return delegate.newDuration(durationInMilliSeconds);
        }
        public Duration newDuration(
                 boolean isPositive, BigInteger years, BigInteger months, BigInteger days, BigInteger hours, BigInteger minutes, BigDecimal seconds) {
            return delegate.newDuration(isPositive, years, months, days, hours, minutes, seconds);
        }
        public XMLGregorianCalendar newXMLGregorianCalendar() { return delegate.newXMLGregorianCalendar(); }
        public XMLGregorianCalendar newXMLGregorianCalendar(String lexicalRepresentation) {
            return delegate.newXMLGregorianCalendar(lexicalRepresentation);
        }
        public XMLGregorianCalendar newXMLGregorianCalendar(GregorianCalendar cal) {
            return delegate.newXMLGregorianCalendar(cal);
        }
        public XMLGregorianCalendar newXMLGregorianCalendar(
                 BigInteger year, int month, int day, int hour, int minute, int second, BigDecimal fractionalSecond, int timezone) {
            return delegate.newXMLGregorianCalendar(year, month, day, hour, minute, second, fractionalSecond, timezone);
        }
    }

    static class Span extends Duration {
        final Duration delegate;
        Span(Duration delegate) { super(); this.delegate = delegate; }
        public int getSign() { return delegate.getSign(); }
        public Number getField(DatatypeConstants.Field field) { return delegate.getField(field); }
        public boolean isSet(DatatypeConstants.Field field) { return delegate.isSet(field); }
        public Duration add(Duration rhs) { return delegate.add(rhs); }
        public void addTo(Calendar calendar) { delegate.addTo(calendar); }
        public Duration multiply(BigDecimal factor) { return delegate.multiply(factor); }
        public Duration negate() { return delegate.negate(); }
        public Duration normalizeWith(Calendar startTimeInstant) {
            return delegate.normalizeWith(startTimeInstant);
        }
        public int compare(Duration duration) { return delegate.compare(duration); }
        public int hashCode() { return delegate.hashCode(); }
    }

    static class Timestamp extends XMLGregorianCalendar {
        final XMLGregorianCalendar delegate;
        Timestamp(XMLGregorianCalendar delegate) { super(); this.delegate = delegate; }
        public void clear() { delegate.clear(); }
        public void reset() { delegate.reset(); }
        public void setYear(BigInteger year) { delegate.setYear(year); }
        public void setYear(int year) { delegate.setYear(year); }
        public void setMonth(int month) { delegate.setMonth(month); }
        public void setDay(int day) { delegate.setDay(day); }
        public void setTimezone(int offset) { delegate.setTimezone(offset); }
        public void setHour(int hour) { delegate.setHour(hour); }
        public void setMinute(int minute) { delegate.setMinute(minute); }
        public void setSecond(int second) { delegate.setSecond(second); }
        public void setMillisecond(int millisecond) { delegate.setMillisecond(millisecond); }
        public void setFractionalSecond(BigDecimal fractional) { delegate.setFractionalSecond(fractional); }
        public BigInteger getEon() { return delegate.getEon(); }
        public int getYear() { return delegate.getYear(); }
        public BigInteger getEonAndYear() { return delegate.getEonAndYear(); }
        public int getMonth() { return delegate.getMonth(); }
        public int getDay() { return delegate.getDay(); }
        public int getTimezone() { return delegate.getTimezone(); }
        public int getHour() { return delegate.getHour(); }
        public int getMinute() { return delegate.getMinute(); }
        public int getSecond() { return delegate.getSecond(); }
        public BigDecimal getFractionalSecond() { return delegate.getFractionalSecond(); }
        public int compare(XMLGregorianCalendar xmlGregorianCalendar) {
            return delegate.compare(xmlGregorianCalendar);
        }
        public XMLGregorianCalendar normalize() { return delegate.normalize(); }
        public String toXMLFormat() { return delegate.toXMLFormat(); }
        public QName getXMLSchemaType() { return delegate.getXMLSchemaType(); }
        public boolean isValid() { return delegate.isValid(); }
        public void add(Duration duration) { delegate.add(duration); }
        public GregorianCalendar toGregorianCalendar() { return delegate.toGregorianCalendar(); }
        public GregorianCalendar toGregorianCalendar(
                 TimeZone timezone, Locale aLocale, XMLGregorianCalendar defaults) {
            return delegate.toGregorianCalendar(timezone, aLocale, defaults);
        }
        public TimeZone getTimeZone(int defaultZoneoffset) { return delegate.getTimeZone(defaultZoneoffset); }
        public Object clone() { return delegate.clone(); }
    }

    @Test void explicitProviderAndInheritedOverloadsKeepFractionalSeconds() throws Exception {
        var name = DatatypeFactory.newDefaultInstance().getClass().getName();
        var factory = new Dates(DatatypeFactory.newInstance(name, getClass().getClassLoader()));
        assertThrows(DatatypeConfigurationException.class,
                () -> DatatypeFactory.newInstance("missing.Provider", getClass().getClassLoader()));
        var date = new Timestamp(factory.newXMLGregorianCalendar(2024, 2, 29, 23, 59, 59, 750, 0));
        var span = new Span(factory.newDurationDayTime(1500));
        assertEquals(750, date.getMillisecond());
        assertEquals(1, span.getSeconds());
        assertEquals(1500L, span.getTimeInMillis(date.toGregorianCalendar()));
        date.add(span);
        assertEquals("2024-03-01T00:00:01.250Z", date.toString());
        assertEquals(250, date.getMillisecond());
        date.setTime(2, 3, 4, 7);
        assertEquals("2024-03-01T02:03:04.007Z", date.toXMLFormat());
        assertThrows(IllegalArgumentException.class, () -> date.setTime(0, 0, 0, 1000));
        var start = new Span(factory.newDuration("PT5S"));
        assertEquals(3500, start.subtract(span).getTimeInMillis(date.toGregorianCalendar()));
    }
}
