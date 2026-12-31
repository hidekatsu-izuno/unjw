// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class CollectionScenarioTest {

    @Test
    void caseArrayDequeRemoveFirstOccurrence12942() throws Exception {
        java.util.ArrayDeque value = new java.util.ArrayDeque(List.of("one","two"));
        assertEquals(true, value.removeFirstOccurrence("one"));
    }

    @Test
    void caseArrayDequeRemoveLastOccurrence12943() throws Exception {
        java.util.ArrayDeque value = new java.util.ArrayDeque(List.of("one","two"));
        assertEquals(true, value.removeLastOccurrence("one"));
    }

    @Test
    void caseArrayDequeContains12961() throws Exception {
        java.util.ArrayDeque value = new java.util.ArrayDeque(List.of("one","two"));
        assertEquals(true, value.contains("one"));
    }

    @Test
    void caseArrayListIndexOf12976() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals(0, value.indexOf("one"));
    }

    @Test
    void caseArrayListLastIndexOf12977() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals(0, value.lastIndexOf("one"));
    }

    @Test
    void caseArrayListGetFirst12982() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals("one", value.getFirst());
    }

    @Test
    void caseArrayListGetLast12983() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals("three", value.getLast());
    }

    @Test
    void caseArrayListRemoveFirst12990() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals("one", value.removeFirst());
    }

    @Test
    void caseArrayListRemoveLast12991() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals("three", value.removeLast());
    }

    @Test
    void caseArrayListRemove12994() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals(true, value.remove("one"));
    }

    @Test
    void caseArrayListAddAll12997() throws Exception {
        java.util.ArrayList value = new java.util.ArrayList(List.of("one","two","three"));
        assertEquals(false, value.addAll(1, java.util.List.of()));
    }

    @Test
    void caseCalendarIsWeekDateSupported13383() throws Exception {
        java.util.Calendar value = new GregorianCalendar(TimeZone.getTimeZone("UTC"), Locale.ROOT);
        assertEquals(true, value.isWeekDateSupported());
    }

    @Test
    void caseCalendarGetWeekYear13384() throws Exception {
        java.util.Calendar value = new GregorianCalendar(TimeZone.getTimeZone("UTC"), Locale.ROOT);
        assertEquals(2027, value.getWeekYear());
    }

    @Test
    void caseCalendarGetWeeksInWeekYear13386() throws Exception {
        java.util.Calendar value = new GregorianCalendar(TimeZone.getTimeZone("UTC"), Locale.ROOT);
        assertEquals(52, value.getWeeksInWeekYear());
    }

    @Test
    void caseCurrencyToString13545() throws Exception {
        java.util.Currency value = Currency.getInstance("JPY");
        assertEquals("JPY", value.toString());
    }

    @Test
    void caseDictionaryIsEmpty13615() throws Exception {
        java.util.Dictionary value = new java.util.Hashtable(Map.of("one","two"));
        assertEquals(false, value.isEmpty());
    }

    @Test
    void caseDictionaryElements13617() throws Exception {
        java.util.Dictionary value = new java.util.Hashtable(Map.of("one","two"));
        assertEquals(true, value.elements().hasMoreElements());
    }

    @Test
    void caseDictionaryGet13618() throws Exception {
        java.util.Dictionary value = new java.util.Hashtable(Map.of("one","two"));
        assertEquals("two", value.get("one"));
    }

    @Test
    void caseDictionaryRemove13620() throws Exception {
        java.util.Dictionary value = new java.util.Hashtable(Map.of("one","two"));
        assertEquals("two", value.remove("one"));
    }

    @Test
    void caseGregorianCalendarEquals13741() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseGregorianCalendarGetMinimum13746() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(1, value.getMinimum(1));
    }

    @Test
    void caseGregorianCalendarGetMaximum13747() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(292278994, value.getMaximum(1));
    }

    @Test
    void caseGregorianCalendarGetGreatestMinimum13748() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(1, value.getGreatestMinimum(1));
    }

    @Test
    void caseGregorianCalendarGetLeastMaximum13749() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(292269054, value.getLeastMaximum(1));
    }

    @Test
    void caseGregorianCalendarGetActualMinimum13750() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(1, value.getActualMinimum(1));
    }

    @Test
    void caseGregorianCalendarGetActualMaximum13751() throws Exception {
        java.util.GregorianCalendar value = new GregorianCalendar(2024,1,29);
        assertEquals(292278994, value.getActualMaximum(1));
    }

    @Test
    void caseLinkedListRemoveLast13998() throws Exception {
        java.util.LinkedList value = new java.util.LinkedList(List.of("one","two"));
        assertEquals("two", value.removeLast());
    }

    @Test
    void caseLinkedListRemove14004() throws Exception {
        java.util.LinkedList value = new java.util.LinkedList(List.of("one","two"));
        assertEquals(true, value.remove("one"));
    }

    @Test
    void caseLocaleOf14131() throws Exception {
        assertEquals("one", java.util.Locale.of("one").toString());
    }

    @Test
    void caseNavigableMapReversed14321() throws Exception {
        java.util.NavigableMap value = new java.util.TreeMap(Map.of("one","two"));
        assertEquals("{one=two}", value.reversed().toString());
    }

    @Test
    void caseSimpleTimeZoneToString14800() throws Exception {
        java.util.SimpleTimeZone value = new SimpleTimeZone(3600000,"test");
        assertEquals("java.util.SimpleTimeZone[id=test,offset=3600000,dstSavings=3600000,useDaylight=false,startYear=0,startMode=0,startMonth=0,startDay=0,startDayOfWeek=0,startTime=0,startTimeMode=0,endMode=0,endMonth=0,endDay=0,endDayOfWeek=0,endTime=0,endTimeMode=0]", value.toString());
    }

    @Test
    void caseSortedMapPutLast14812() throws Exception {
        java.util.SortedMap value = new java.util.TreeMap(Map.of("one","two"));
        assertThrows(java.lang.UnsupportedOperationException.class, () -> value.putLast("one", "one"));
    }

    @Test
    void caseVectorLastIndexOf15142() throws Exception {
        java.util.Vector value = new java.util.Vector(List.of("one","two"));
        assertEquals(0, value.lastIndexOf("one"));
    }

    @Test
    void caseVectorRemoveElement15151() throws Exception {
        java.util.Vector value = new java.util.Vector(List.of("one","two"));
        assertEquals(true, value.removeElement("one"));
    }

    @Test
    void caseVectorRemove15159() throws Exception {
        java.util.Vector value = new java.util.Vector(List.of("one","two"));
        assertEquals(true, value.remove("one"));
    }

    @Test
    void caseVectorToString15171() throws Exception {
        java.util.Vector value = new java.util.Vector(List.of("one","two"));
        assertEquals("[one, two]", value.toString());
    }

    @Test
    void caseCopyOnWriteArrayListLastIndexOf15694() throws Exception {
        java.util.concurrent.CopyOnWriteArrayList value = new java.util.concurrent.CopyOnWriteArrayList(List.of("one","two"));
        assertEquals(0, value.lastIndexOf("one"));
    }

    @Test
    void caseAttributesGet17157() throws Exception {
        java.util.jar.Attributes value = new java.util.jar.Attributes();
        assertNull(value.get("one"));
    }

    @Test
    void caseAttributesRemove17162() throws Exception {
        java.util.jar.Attributes value = new java.util.jar.Attributes();
        assertNull(value.remove("one"));
    }

    @Test
    void caseAttributesContainsValue17163() throws Exception {
        java.util.jar.Attributes value = new java.util.jar.Attributes();
        assertEquals(false, value.containsValue("one"));
    }

    @Test
    void caseMatcherHasTransparentBounds17396() throws Exception {
        java.util.regex.Matcher value = java.util.regex.Pattern.compile("a+").matcher("baab");
        assertEquals(false, value.hasTransparentBounds());
    }

    @Test
    void caseMatcherHasAnchoringBounds17398() throws Exception {
        java.util.regex.Matcher value = java.util.regex.Pattern.compile("a+").matcher("baab");
        assertEquals(true, value.hasAnchoringBounds());
    }

    @Test
    void casePatternToString17418() throws Exception {
        java.util.regex.Pattern value = java.util.regex.Pattern.compile("a+");
        assertEquals("a+", value.toString());
    }

    @Test
    void caseZipEntryToString18006() throws Exception {
        java.util.zip.ZipEntry value = new java.util.zip.ZipEntry("sample.txt");
        assertEquals("sample.txt", value.toString());
    }
}
