// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.InvalidObjectException;
import java.nio.charset.StandardCharsets;
import java.text.*;
import java.text.spi.CollatorProvider;
import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class FormatExtensionTest {
    static class Label extends AttributedCharacterIterator.Attribute {
        Label(String name) { super(name); }
        String label() { return super.getName(); }
        Object resolve() throws InvalidObjectException { return super.readResolve(); }
    }
    static class Argument extends MessageFormat.Field {
        Argument(String name) { super(name); }
        Object resolve() throws InvalidObjectException { return super.readResolve(); }
    }
    static class Digit extends NumberFormat.Field {
        Digit(String name) { super(name); }
        Object resolve() throws InvalidObjectException { return super.readResolve(); }
    }

    @Test void inheritedResolutionRejectsCustomFieldsEvenWithReservedNames() {
        var label = new Label("language");
        assertEquals("language", label.label());
        assertThrows(InvalidObjectException.class, label::resolve);
        assertThrows(InvalidObjectException.class, new Argument("message argument field")::resolve);
        assertThrows(InvalidObjectException.class, new Digit("integer")::resolve);
    }

    static class Unit extends Format.Field {
        Unit() { super("unit"); }
    }

    static class Kilograms extends Format {
        static final Format.Field UNIT = new Unit();
        Kilograms() { super(); }
        public StringBuffer format(Object value, StringBuffer out, FieldPosition pos) {
            out.append(value).append(' ');
            if (pos.getFieldAttribute() == UNIT) {
                pos.setBeginIndex(out.length());
                pos.setEndIndex(out.length() + 2);
            }
            return out.append("kg");
        }
        public Object parseObject(String input, ParsePosition pos) {
            int end = input.indexOf(" kg", pos.getIndex());
            if (end < 0) {
                pos.setErrorIndex(pos.getIndex());
                return null;
            }
            int result = Integer.parseInt(input.substring(pos.getIndex(), end));
            pos.setIndex(end + 3);
            return result;
        }
    }

    @Test void positionsIncludeTheExistingBufferAndParsingCanResumeAfterTheUnit() throws Exception {
        Format weight = new Kilograms();
        var pos = new FieldPosition(Kilograms.UNIT);
        var out = weight.format(42, new StringBuffer("net "), pos);
        assertEquals("kg", out.substring(pos.getBeginIndex(), pos.getEndIndex()));
        var parse = new ParsePosition(4);
        assertEquals(42, weight.parseObject(out + " extra", parse));
        assertEquals(9, parse.getIndex());
        assertThrows(ParseException.class, () -> weight.parseObject("3 lb"));
    }

    static class Decimal extends NumberFormat {
        Decimal() { super(); }
        public StringBuffer format(long n, StringBuffer out, FieldPosition p) { return out.append("L").append(n); }
        public StringBuffer format(double n, StringBuffer out, FieldPosition p) { return out.append("D").append(n); }
        public Number parse(String s, ParsePosition pos) { return NumberFormat.getInstance(Locale.US).parse(s, pos); }
    }

    @Test void objectFormatterDispatchesWholeNumbersWithoutLosingPrecision() throws Exception {
        Format format = new Decimal();
        assertEquals("L9007199254740993", format.format(9007199254740993L));
        assertEquals("D2.5", format.format(2.5));
        assertEquals(1200L, format.parseObject("1,200"));
        assertThrows(IllegalArgumentException.class, () -> format.format("2"));
    }

    static class Key extends CollationKey {
        Key(String input) { super(input); }
        public int compareTo(CollationKey other) { return Arrays.compareUnsigned(toByteArray(), other.toByteArray()); }
        public byte[] toByteArray() { return getSourceString().toLowerCase(Locale.ROOT).getBytes(StandardCharsets.UTF_8); }
    }

    static class Folded extends Collator {
        Folded() { super(); }
        public int compare(String a, String b) { return getCollationKey(a).compareTo(getCollationKey(b)); }
        public CollationKey getCollationKey(String s) { return new Key(s); }
        public int hashCode() { return getStrength(); }
    }

    static class Sorting extends CollatorProvider {
        Sorting() { super(); }
        public Locale[] getAvailableLocales() { return new Locale[]{Locale.US}; }
        public Collator getInstance(Locale l) { return new Folded(); }
    }

    @Test void keysRetainOriginalTextAndCloneHasIndependentStrength() {
        CollatorProvider provider = new Sorting();
        Collator c = provider.getInstance(Locale.US);
        var copy = (Collator) c.clone();
        assertEquals(c, copy);
        copy.setStrength(Collator.PRIMARY);
        assertNotEquals(c, copy);
        assertEquals("Beta", c.getCollationKey("Beta").getSourceString());
        var names = new TreeSet<String>(c);
        names.addAll(List.of("Beta", "alpha", "ALPHA"));
        assertEquals(List.of("alpha", "Beta"), List.copyOf(names));
    }

    static class Graphemes extends BreakIterator {
        final BreakIterator delegate = BreakIterator.getCharacterInstance(Locale.US);
        Graphemes() { super(); }
        public int first() { return delegate.first(); }
        public int last() { return delegate.last(); }
        public int next(int n) { return delegate.next(n); }
        public int next() { return delegate.next(); }
        public int previous() { return delegate.previous(); }
        public int following(int offset) { return delegate.following(offset); }
        public int current() { return delegate.current(); }
        public CharacterIterator getText() { return delegate.getText(); }
        public void setText(CharacterIterator text) { delegate.setText(text); }
    }

    @Test void inheritedBoundarySearchNeverSplitsASurrogatePair() {
        BreakIterator it = new Graphemes();
        it.setText("x😀z");
        assertFalse(it.isBoundary(2));
        assertTrue(it.isBoundary(3));
        assertEquals(1, it.preceding(3));
        assertEquals(0, it.preceding(1));
        assertEquals(BreakIterator.DONE, it.preceding(0));
    }

    @Test void formatterPassesPrecisionWidthAndFlagsToCustomValues() {
        Formattable value = (formatter, flags, width, precision) -> {
            assertEquals(FormattableFlags.LEFT_JUSTIFY | FormattableFlags.UPPERCASE, flags);
            formatter.format("%-" + width + "s", "sample".substring(0, precision).toUpperCase(formatter.locale()));
        };
        try (var out = new Formatter(Locale.US)) {
            value.formatTo(out, FormattableFlags.LEFT_JUSTIFY | FormattableFlags.UPPERCASE, 5, 3);
            assertEquals("SAM  ", out.toString());
            assertEquals(out.toString(), String.format(Locale.US, "%-5.3S", value));
        }
        var error = assertThrows(IllegalFormatException.class, () -> String.format("%-s", value));
        assertInstanceOf(MissingFormatWidthException.class, error);
    }
}
