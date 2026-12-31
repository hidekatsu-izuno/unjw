// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.print.attribute.*;
import javax.print.attribute.standard.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintStateBehaviorTest {
    @Test void changesInSeverityMoveAReasonBetweenLiveViews() {
        var reasons = new PrinterStateReasons(1, 0.75f);
        var warnings = reasons.printerStateReasonSet(Severity.WARNING);
        var errors = reasons.printerStateReasonSet(Severity.ERROR);
        reasons.put(PrinterStateReason.MEDIA_LOW, Severity.WARNING);
        reasons.put(PrinterStateReason.DOOR_OPEN, Severity.ERROR);
        assertEquals(Set.of(PrinterStateReason.MEDIA_LOW), warnings);
        assertEquals(Set.of(PrinterStateReason.DOOR_OPEN), errors);
        assertEquals(Severity.WARNING, reasons.put(PrinterStateReason.MEDIA_LOW, Severity.ERROR));
        assertTrue(warnings.isEmpty());
        assertEquals(2, errors.size());
        assertThrows(UnsupportedOperationException.class, () -> errors.remove(PrinterStateReason.DOOR_OPEN));
        assertThrows(IllegalArgumentException.class, () -> new PrinterStateReasons(2, 0));
        assertThrows(IllegalArgumentException.class, () -> new PrinterStateReasons(-1));
        assertTrue(new PrinterStateReasons(0).isEmpty());
    }

    @Test void jobReasonsDeduplicateAndRejectNullWithoutChangingContents() {
        var reasons = new JobStateReasons(1);
        assertTrue(reasons.add(JobStateReason.JOB_QUEUED));
        assertFalse(reasons.add(JobStateReason.JOB_QUEUED));
        assertThrows(NullPointerException.class, () -> reasons.add(null));
        assertEquals(Set.of(JobStateReason.JOB_QUEUED), reasons);
        assertThrows(IllegalArgumentException.class, () -> new JobStateReasons(-1));
    }

    @Test void printableAreaUsesMillimetresByDefaultAndRetainsPhysicalSize() {
        var area = new MediaPrintableArea(1, 2, 4, 6, MediaPrintableArea.INCH);
        assertEquals(area.toString(MediaPrintableArea.MM, "mm"), area.toString());
        assertArrayEquals(new float[]{25.4f, 50.8f, 101.6f, 152.4f}, area.getPrintableArea(MediaPrintableArea.MM), 0.001f);
        assertThrows(IllegalArgumentException.class, () -> area.getPrintableArea(0));
    }

    @Test void replacingOwnerKeepsOnlyOneAttributeInTheRequest() {
        var settings = new HashPrintRequestAttributeSet();
        var first = new DialogOwner();
        assertNull(first.getOwner());
        assertTrue(settings.add(first));
        var second = new DialogOwner(null);
        settings.add(second);
        assertEquals(1, settings.size());
        assertSame(second, settings.get(DialogOwner.class));
    }
}
