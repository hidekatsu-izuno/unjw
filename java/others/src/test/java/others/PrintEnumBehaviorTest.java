// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import javax.print.attribute.EnumSyntax;
import javax.print.attribute.standard.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintEnumBehaviorTest {
    private static Object roundTrip(Object value) throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(value); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            return in.readObject();
        }
    }

    private static Object invoke(EnumSyntax value, String name) throws Exception {
        var method = value.getClass().getDeclaredMethod(name);
        method.setAccessible(true);
        var result = method.invoke(value);
        InvocationEvidence.record(method);
        return result;
    }

    private static void checkTables(EnumSyntax expected, String label) throws Exception {
        String[] names = (String[]) invoke(expected, "getStringTable");
        EnumSyntax[] values = (EnumSyntax[]) invoke(expected, "getEnumValueTable");
        int offset = expected instanceof OrientationRequested ? (int) invoke(expected, "getOffset") : 0;
        assertEquals(names.length, values.length);
        assertEquals(label, names[expected.getValue() - offset]);
        assertSame(expected, values[expected.getValue() - offset]);
        for (int i = 0; i < names.length; i++) {
            if (values[i] == null) continue;
            assertEquals(i + offset, values[i].getValue());
            assertEquals(names[i], values[i].toString());
            assertSame(values[i], roundTrip(values[i]));
        }
    }

    private static void checkRestore(EnumSyntax expected, String label) throws Exception {
        checkTables(expected, label);
        var constructor = expected.getClass().getDeclaredConstructor(int.class);
        constructor.setAccessible(true);
        var copy = constructor.newInstance(expected.getValue());
        InvocationEvidence.record(constructor);
        assertNotSame(expected, copy);
        assertEquals(label, copy.toString());
        assertSame(expected, roundTrip(copy));
        var invalid = constructor.newInstance(999);
        assertEquals("999", invalid.toString());
        assertThrows(InvalidObjectException.class, () -> roundTrip(invalid));
    }

    @Test void colorCapabilitiesAndDialogSettingsSurviveSerialization() throws Exception {
        checkRestore(Chromaticity.COLOR, "color");
        checkRestore(ColorSupported.NOT_SUPPORTED, "not-supported");
        checkRestore(DialogTypeSelection.COMMON, "common");
        checkRestore(Fidelity.FIDELITY_TRUE, "true");
    }

    @Test void deviceStatesResolveToCanonicalInstances() throws Exception {
        checkRestore(PrinterIsAcceptingJobs.ACCEPTING_JOBS, "accepting-jobs");
        checkRestore(PrinterState.PROCESSING, "processing");
        checkRestore(Severity.WARNING, "warning");
    }

    @Test void pageLayoutPreservesOrientationOffsetAndDuplexAliases() throws Exception {
        checkRestore(OrientationRequested.LANDSCAPE, "landscape");
        checkRestore(SheetCollate.COLLATED, "collated");
        checkRestore(Sides.DUPLEX, "two-sided-long-edge");
        assertSame(Sides.TWO_SIDED_SHORT_EDGE, roundTrip(Sides.TUMBLE));
        checkTables(PresentationDirection.TOBOTTOM_TORIGHT, "tobottom-toright");
    }

    @Test void outputBinAndMediaKeepTheirOwnValueDomains() throws Exception {
        checkRestore(OutputBin.FACE_UP, "face-up");
        class Paper extends Media { Paper(int id) { super(id); } }
        Media paper = new Paper(815);
        assertTrue(paper.equals(new Paper(815)));
        assertFalse(paper.equals(new Paper(816)));
        assertFalse(paper.equals(OutputBin.FACE_UP));
    }
}
