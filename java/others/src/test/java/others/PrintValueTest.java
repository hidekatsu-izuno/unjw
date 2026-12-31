// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.URI;
import java.util.*;
import javax.print.attribute.*;
import javax.print.attribute.standard.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintValueTest {
    private static class Resolution extends ResolutionSyntax {
        Resolution(int x, int y, int unit) { super(x, y, unit); }
        void verifyInternalUnits() {
            assertEquals(25400, super.getCrossFeedResolutionDphi());
            assertEquals(50800, super.getFeedResolutionDphi());
        }
    }

    @Test void dpiAndDpcmRepresentTheSameResolution() {
        var dots = new Resolution(254, 508, ResolutionSyntax.DPI);
        dots.verifyInternalUnits();
        ResolutionSyntax metric = new Resolution(100, 200, ResolutionSyntax.DPCM);
        assertTrue(metric.equals(dots));
        assertEquals(metric.hashCode(), dots.hashCode());
        assertEquals(254, metric.getCrossFeedResolution(ResolutionSyntax.DPI));
        assertEquals("25400x50800 dphi", metric.toString());
        assertThrows(IllegalArgumentException.class, () -> metric.getCrossFeedResolution(0));
    }

    private static class Paper extends Size2DSyntax {
        Paper(float x, float y) { super(x, y, INCH); }
        Paper(int x, int y) { super(x, y, MM); }
        void verifyInternalUnits() {
            assertEquals(127000, super.getXMicrometers());
            assertEquals(254000, super.getYMicrometers());
        }
    }

    @Test void physicalDimensionsCompareAcrossUnits() {
        var inches = new Paper(5f, 10f);
        inches.verifyInternalUnits();
        Size2DSyntax metric = new Paper(127, 254);
        assertTrue(metric.equals(inches));
        assertEquals(inches.hashCode(), metric.hashCode());
        assertEquals("127000x254000 um", metric.toString());
        assertThrows(IllegalArgumentException.class, () -> new Paper(-1, 0));
        assertThrows(IllegalArgumentException.class, () -> new MediaSize(10f, 5f, MediaSize.INCH));
        assertThrows(IllegalArgumentException.class,
                () -> new MediaSize(10f, 5f, MediaSize.INCH, MediaSizeName.ISO_A4));
        assertThrows(IllegalArgumentException.class,
                () -> new MediaSize(10, 5, MediaSize.MM, MediaSizeName.ISO_A4));
    }

    private static class Ranges extends SetOfIntegerSyntax {
        Ranges(String s) { super(s); }
        Ranges(int[][] values) { super(values); }
        Ranges(int n) { super(n); }
        Ranges(int a, int b) { super(a, b); }
    }

    @Test void adjacentAndOverlappingIntervalsAreMerged() {
        SetOfIntegerSyntax parsed = new Ranges("7, 2-3, 1:2, 4");
        assertEquals("1-4,7", parsed.toString());
        assertTrue(parsed.equals(new Ranges(new int[][]{{1, 4}, {7}})));
        assertEquals(new Ranges(3), new Ranges(3, 3));
        assertEquals("5", new PageRanges(5).toString());
        assertTrue(new CopiesSupported(2).contains(2));
        assertTrue(new NumberUpSupported(new int[][]{{1, 2}, {4}}).contains(4));
        assertThrows(IllegalArgumentException.class, () -> new Ranges("2-"));
        assertThrows(IllegalArgumentException.class, () -> new PageRanges(0));
    }

    private static class Number extends IntegerSyntax {
        Number(int n) { super(n); }
        Number(int n, int min, int max) { super(n, min, max); }
    }

    @Test void boundsAreInclusiveAndDoNotAffectEquality() {
        IntegerSyntax number = new Number(-2, -2, 8);
        assertTrue(number.equals(new Number(-2)));
        assertEquals(number.hashCode(), new Number(-2).hashCode());
        assertEquals("-2", number.toString());
        assertThrows(IllegalArgumentException.class, () -> new Number(9, -2, 8));
    }

    private static class Deadline extends DateTimeSyntax {
        Deadline(Date value) { super(value); }
    }

    @Test void dateGetterCopiesButConstructorRetainsInput() {
        Date date = new Date(5000);
        DateTimeSyntax deadline = new Deadline(date);
        deadline.getValue().setTime(1);
        var original = new Deadline(new Date(5000));
        assertTrue(deadline.equals(original));
        assertEquals(original.hashCode(), deadline.hashCode());
        assertEquals(new Date(5000).toString(), deadline.toString());
        date.setTime(0);
        assertEquals(new Date(0), deadline.getValue());
        assertFalse(deadline.equals(original));
    }

    private static class Label extends TextSyntax {
        Label(Locale locale) { super("print", locale); }
    }

    @Test void textEqualityIncludesLocale() {
        TextSyntax english = new Label(Locale.US);
        assertEquals("print", english.toString());
        assertTrue(english.equals(new Label(Locale.US)));
        assertFalse(english.equals(new Label(Locale.UK)));
        assertEquals(new Label(Locale.US).hashCode(), english.hashCode());
    }

    private static class Location extends URISyntax {
        Location(URI uri) { super(uri); }
    }

    @Test void uriRetainsEscapingAndComparesByValue() {
        var address = URI.create("file:/a%20b");
        URISyntax location = new Location(address);
        assertEquals(address, location.getURI());
        assertEquals("file:/a%20b", location.toString());
        var copy = new Location(URI.create("file:/a%20b"));
        assertTrue(location.equals(copy));
        assertEquals(copy.hashCode(), location.hashCode());
        assertThrows(NullPointerException.class, () -> new Location(null));
    }

    private static class JobSet extends HashAttributeSet {
        JobSet() { super(PrintJobAttribute.class); }
        JobSet(Attribute item) { super(item, PrintJobAttribute.class); }
        JobSet(Attribute[] items) { super(items, PrintJobAttribute.class); }
        JobSet(AttributeSet set) { super(set, PrintJobAttribute.class); }
    }

    @Test void jobSetsReplaceByCategoryAndRejectPrinterAttributes() {
        Attribute item = new Copies(2);
        assertEquals("copies", item.getName());
        assertEquals(Copies.class, item.getCategory());
        var jobs = new HashPrintJobAttributeSet();
        jobs.add(item);
        var services = new HashPrintServiceAttributeSet();
        services.add(PrinterState.IDLE);
        for (var set : List.of(new JobSet(), new JobSet(item), new JobSet(new Attribute[]{item}), new JobSet(jobs))) {
            assertTrue(set.add(new Copies(3)));
            assertEquals(1, set.size());
            assertEquals(new Copies(3), set.get(item.getCategory()));
            assertThrows(ClassCastException.class, () -> set.add(PrinterState.IDLE));
        }
        assertThrows(ClassCastException.class, () -> new JobSet(services));
        assertEquals(item, jobs.get(Copies.class));
    }

    private static class Unknown extends EnumSyntax {
        Unknown() { super(42); }
        Object canonical() throws ObjectStreamException { return super.readResolve(); }
        void verifyNoTables() {
            assertNull(super.getStringTable());
            assertNull(super.getEnumValueTable());
        }
    }

    @Test void enumWithoutTablesUsesNumericFallbackAndCannotResolve() {
        var unknown = new Unknown();
        unknown.verifyNoTables();
        assertEquals("42", unknown.toString());
        assertThrows(InvalidObjectException.class, unknown::canonical);
    }

    @Test void serializedAttributesResolveToCanonicalInstances() throws Exception {
        for (EnumSyntax value : List.of(OutputBin.BOTTOM, Chromaticity.COLOR, ColorSupported.SUPPORTED,
                DialogTypeSelection.COMMON, Fidelity.FIDELITY_TRUE, OrientationRequested.PORTRAIT,
                PresentationDirection.TOBOTTOM_TORIGHT, PrinterIsAcceptingJobs.ACCEPTING_JOBS,
                PrinterState.IDLE, Severity.ERROR, SheetCollate.COLLATED, Sides.DUPLEX)) {
            assertSame(value, value.clone());
            assertEquals(value.getValue(), value.hashCode());
            var bytes = new ByteArrayOutputStream();
            try (var out = new ObjectOutputStream(bytes)) {
                out.writeObject(value);
            }
            try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                assertSame(value, in.readObject());
            }
        }
    }
}
