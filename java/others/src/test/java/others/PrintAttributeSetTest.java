// SPDX-License-Identifier: Apache-2.0

package others;

import javax.print.attribute.*;
import javax.print.attribute.standard.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintAttributeSetTest {
    @Test
    void categoryChecksRejectAnUnrelatedClass() {
        Copies copies = new Copies(2);
        assertSame(copies, AttributeSetUtilities.verifyAttributeValue(copies, PrintRequestAttribute.class));
        assertThrows(ClassCastException.class,
                () -> AttributeSetUtilities.verifyAttributeValue(copies, PrintServiceAttribute.class));
        AttributeSetUtilities.verifyCategoryForValue(Copies.class, copies);
        assertThrows(IllegalArgumentException.class,
                () -> AttributeSetUtilities.verifyCategoryForValue(JobName.class, copies));
    }

    @Test
    void genericViewsShareUpdatesButCopiesAreIndependent() {
        Attribute first = new Copies(1);
        Attribute second = new Copies(2);
        AttributeSet set = new HashAttributeSet(first);
        AttributeSet readOnly = AttributeSetUtilities.unmodifiableView(set);
        AttributeSet mutable = AttributeSetUtilities.synchronizedView(set);
        HashAttributeSet copy = new HashAttributeSet(set);
        assertThrows(UnmodifiableSetException.class, () -> readOnly.add(second));
        assertTrue(mutable.add(second));
        assertTrue(readOnly.containsValue(second));
        assertFalse(readOnly.containsValue(first));
        assertTrue(copy.containsValue(first));
        assertEquals(first.hashCode(), copy.hashCode());
        assertTrue(set.addAll(copy));
        assertEquals(copy, readOnly);
        HashAttributeSet combined = new HashAttributeSet(new Attribute[]{first, second});
        assertEquals(1, combined.size());
        assertTrue(combined.containsValue(second));
        combined.clear();
        assertTrue(combined.isEmpty());
    }

    @Test
    void docViewsShareUpdatesButCopiesAreIndependent() {
        DocAttribute first = Sides.ONE_SIDED;
        DocAttribute second = Sides.DUPLEX;
        DocAttributeSet set = new HashDocAttributeSet(first);
        DocAttributeSet readOnly = AttributeSetUtilities.unmodifiableView(set);
        DocAttributeSet mutable = AttributeSetUtilities.synchronizedView(set);
        HashDocAttributeSet copy = new HashDocAttributeSet(set);
        assertThrows(UnmodifiableSetException.class, () -> readOnly.add(second));
        assertTrue(mutable.add(second));
        assertSame(second, InvocationEvidence.observed(DocAttribute.class,
                readOnly.get(first.getCategory())));
        assertTrue(readOnly.containsValue(second));
        assertFalse(readOnly.containsValue(first));
        assertTrue(copy.containsValue(first));
        assertEquals(first.hashCode(), copy.hashCode());
        assertTrue(set.addAll(copy));
        assertEquals(copy, readOnly);
        HashDocAttributeSet combined = new HashDocAttributeSet(new DocAttribute[]{first, second});
        assertEquals(1, combined.size());
        assertTrue(combined.containsValue(second));
        combined.clear();
        assertTrue(combined.isEmpty());
    }

    @Test
    void printRequestViewsShareUpdatesButCopiesAreIndependent() {
        PrintRequestAttribute first = new Copies(3);
        PrintRequestAttribute second = new Copies(4);
        PrintRequestAttributeSet set = new HashPrintRequestAttributeSet(first);
        PrintRequestAttributeSet readOnly = AttributeSetUtilities.unmodifiableView(set);
        PrintRequestAttributeSet mutable = AttributeSetUtilities.synchronizedView(set);
        HashPrintRequestAttributeSet copy = new HashPrintRequestAttributeSet(set);
        assertThrows(UnmodifiableSetException.class, () -> readOnly.add(second));
        assertTrue(mutable.add(second));
        assertSame(second, InvocationEvidence.observed(PrintRequestAttribute.class,
                readOnly.get(first.getCategory())));
        assertTrue(readOnly.containsValue(second));
        assertFalse(readOnly.containsValue(first));
        assertTrue(copy.containsValue(first));
        assertEquals(first.hashCode(), copy.hashCode());
        assertTrue(set.addAll(copy));
        assertEquals(copy, readOnly);
        HashPrintRequestAttributeSet combined = new HashPrintRequestAttributeSet(new PrintRequestAttribute[]{first, second});
        assertEquals(1, combined.size());
        assertTrue(combined.containsValue(second));
        combined.clear();
        assertTrue(combined.isEmpty());
    }

    @Test
    void printJobViewsShareUpdatesButCopiesAreIndependent() {
        PrintJobAttribute first = JobState.PENDING;
        PrintJobAttribute second = JobState.COMPLETED;
        PrintJobAttributeSet set = new HashPrintJobAttributeSet(first);
        PrintJobAttributeSet readOnly = AttributeSetUtilities.unmodifiableView(set);
        PrintJobAttributeSet mutable = AttributeSetUtilities.synchronizedView(set);
        HashPrintJobAttributeSet copy = new HashPrintJobAttributeSet(set);
        assertThrows(UnmodifiableSetException.class, () -> readOnly.add(second));
        assertTrue(mutable.add(second));
        assertSame(second, InvocationEvidence.observed(PrintJobAttribute.class,
                readOnly.get(first.getCategory())));
        assertTrue(readOnly.containsValue(second));
        assertFalse(readOnly.containsValue(first));
        assertTrue(copy.containsValue(first));
        assertEquals(first.hashCode(), copy.hashCode());
        assertTrue(set.addAll(copy));
        assertEquals(copy, readOnly);
        HashPrintJobAttributeSet combined = new HashPrintJobAttributeSet(new PrintJobAttribute[]{first, second});
        assertEquals(1, combined.size());
        assertTrue(combined.containsValue(second));
        combined.clear();
        assertTrue(combined.isEmpty());
    }

    @Test
    void printServiceViewsShareUpdatesButCopiesAreIndependent() {
        PrintServiceAttribute first = PrinterState.IDLE;
        PrintServiceAttribute second = PrinterState.STOPPED;
        PrintServiceAttributeSet set = new HashPrintServiceAttributeSet(first);
        PrintServiceAttributeSet readOnly = AttributeSetUtilities.unmodifiableView(set);
        PrintServiceAttributeSet mutable = AttributeSetUtilities.synchronizedView(set);
        HashPrintServiceAttributeSet copy = new HashPrintServiceAttributeSet(set);
        assertThrows(UnmodifiableSetException.class, () -> readOnly.add(second));
        assertTrue(mutable.add(second));
        assertSame(second, InvocationEvidence.observed(PrintServiceAttribute.class,
                readOnly.get(first.getCategory())));
        assertTrue(readOnly.containsValue(second));
        assertFalse(readOnly.containsValue(first));
        assertTrue(copy.containsValue(first));
        assertEquals(first.hashCode(), copy.hashCode());
        assertTrue(set.addAll(copy));
        assertEquals(copy, readOnly);
        HashPrintServiceAttributeSet combined = new HashPrintServiceAttributeSet(new PrintServiceAttribute[]{first, second});
        assertEquals(1, combined.size());
        assertTrue(combined.containsValue(second));
        combined.clear();
        assertTrue(combined.isEmpty());
    }
}
