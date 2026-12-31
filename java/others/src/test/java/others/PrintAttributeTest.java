// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;
import java.util.Date;
import java.util.Locale;
import javax.print.attribute.standard.*;

import static org.junit.jupiter.api.Assertions.*;

class PrintAttributeTest {
    @Test
    void chromaticitySemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (Chromaticity value : new Chromaticity[] {
                Chromaticity.MONOCHROME,
                Chromaticity.COLOR}) {
            assertEquals(Chromaticity.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void colorSupportedSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (ColorSupported value : new ColorSupported[] {
                ColorSupported.NOT_SUPPORTED,
                ColorSupported.SUPPORTED}) {
            assertEquals(ColorSupported.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void compressionSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (Compression value : new Compression[] {
                Compression.NONE,
                Compression.DEFLATE,
                Compression.GZIP,
                Compression.COMPRESS}) {
            assertEquals(Compression.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void copiesSemantics() {
        var value = new Copies(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new Copies(2));
        assertNotEquals(value, new Copies(3));
        assertThrows(IllegalArgumentException.class, () -> new Copies(-1));
        assertEquals(Copies.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void dateTimeAtCompletedSemantics() {
        var original = new Date(42);
        var value = new DateTimeAtCompleted(original);
        assertEquals(42, value.getValue().getTime());
        original.setTime(100);
        assertEquals(100, value.getValue().getTime());
        value.getValue().setTime(200);
        assertEquals(100, value.getValue().getTime());
        assertEquals(value, new DateTimeAtCompleted(new Date(100)));
        assertThrows(NullPointerException.class, () -> new DateTimeAtCompleted(null));
        assertEquals(DateTimeAtCompleted.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void dateTimeAtCreationSemantics() {
        var original = new Date(42);
        var value = new DateTimeAtCreation(original);
        assertEquals(42, value.getValue().getTime());
        original.setTime(100);
        assertEquals(100, value.getValue().getTime());
        value.getValue().setTime(200);
        assertEquals(100, value.getValue().getTime());
        assertEquals(value, new DateTimeAtCreation(new Date(100)));
        assertThrows(NullPointerException.class, () -> new DateTimeAtCreation(null));
        assertEquals(DateTimeAtCreation.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void dateTimeAtProcessingSemantics() {
        var original = new Date(42);
        var value = new DateTimeAtProcessing(original);
        assertEquals(42, value.getValue().getTime());
        original.setTime(100);
        assertEquals(100, value.getValue().getTime());
        value.getValue().setTime(200);
        assertEquals(100, value.getValue().getTime());
        assertEquals(value, new DateTimeAtProcessing(new Date(100)));
        assertThrows(NullPointerException.class, () -> new DateTimeAtProcessing(null));
        assertEquals(DateTimeAtProcessing.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void dialogTypeSelectionSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (DialogTypeSelection value : new DialogTypeSelection[] {
                DialogTypeSelection.NATIVE,
                DialogTypeSelection.COMMON}) {
            assertEquals(DialogTypeSelection.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void documentNameSemantics() {
        var value = new DocumentName("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new DocumentName("text", Locale.JAPAN));
        assertNotEquals(value, new DocumentName("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new DocumentName(null, Locale.ROOT));
        assertEquals(DocumentName.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void fidelitySemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (Fidelity value : new Fidelity[] {
                Fidelity.FIDELITY_TRUE,
                Fidelity.FIDELITY_FALSE}) {
            assertEquals(Fidelity.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void finishingsSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (Finishings value : new Finishings[] {
                Finishings.NONE,
                Finishings.STAPLE,
                Finishings.COVER,
                Finishings.BIND,
                Finishings.SADDLE_STITCH,
                Finishings.EDGE_STITCH,
                Finishings.STAPLE_TOP_LEFT,
                Finishings.STAPLE_BOTTOM_LEFT,
                Finishings.STAPLE_TOP_RIGHT,
                Finishings.STAPLE_BOTTOM_RIGHT,
                Finishings.EDGE_STITCH_LEFT,
                Finishings.EDGE_STITCH_TOP,
                Finishings.EDGE_STITCH_RIGHT,
                Finishings.EDGE_STITCH_BOTTOM,
                Finishings.STAPLE_DUAL_LEFT,
                Finishings.STAPLE_DUAL_TOP,
                Finishings.STAPLE_DUAL_RIGHT,
                Finishings.STAPLE_DUAL_BOTTOM}) {
            assertEquals(Finishings.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void jobHoldUntilSemantics() {
        var original = new Date(42);
        var value = new JobHoldUntil(original);
        assertEquals(42, value.getValue().getTime());
        original.setTime(100);
        assertEquals(100, value.getValue().getTime());
        value.getValue().setTime(200);
        assertEquals(100, value.getValue().getTime());
        assertEquals(value, new JobHoldUntil(new Date(100)));
        assertThrows(NullPointerException.class, () -> new JobHoldUntil(null));
        assertEquals(JobHoldUntil.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobImpressionsSemantics() {
        var value = new JobImpressions(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobImpressions(2));
        assertNotEquals(value, new JobImpressions(3));
        assertThrows(IllegalArgumentException.class, () -> new JobImpressions(-1));
        assertEquals(JobImpressions.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobImpressionsCompletedSemantics() {
        var value = new JobImpressionsCompleted(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobImpressionsCompleted(2));
        assertNotEquals(value, new JobImpressionsCompleted(3));
        assertThrows(IllegalArgumentException.class, () -> new JobImpressionsCompleted(-1));
        assertEquals(JobImpressionsCompleted.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobKOctetsSemantics() {
        var value = new JobKOctets(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobKOctets(2));
        assertNotEquals(value, new JobKOctets(3));
        assertThrows(IllegalArgumentException.class, () -> new JobKOctets(-1));
        assertEquals(JobKOctets.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobKOctetsProcessedSemantics() {
        var value = new JobKOctetsProcessed(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobKOctetsProcessed(2));
        assertNotEquals(value, new JobKOctetsProcessed(3));
        assertThrows(IllegalArgumentException.class, () -> new JobKOctetsProcessed(-1));
        assertEquals(JobKOctetsProcessed.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobMediaSheetsSemantics() {
        var value = new JobMediaSheets(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobMediaSheets(2));
        assertNotEquals(value, new JobMediaSheets(3));
        assertThrows(IllegalArgumentException.class, () -> new JobMediaSheets(-1));
        assertEquals(JobMediaSheets.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobMediaSheetsCompletedSemantics() {
        var value = new JobMediaSheetsCompleted(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobMediaSheetsCompleted(2));
        assertNotEquals(value, new JobMediaSheetsCompleted(3));
        assertThrows(IllegalArgumentException.class, () -> new JobMediaSheetsCompleted(-1));
        assertEquals(JobMediaSheetsCompleted.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobMessageFromOperatorSemantics() {
        var value = new JobMessageFromOperator("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new JobMessageFromOperator("text", Locale.JAPAN));
        assertNotEquals(value, new JobMessageFromOperator("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new JobMessageFromOperator(null, Locale.ROOT));
        assertEquals(JobMessageFromOperator.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobNameSemantics() {
        var value = new JobName("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new JobName("text", Locale.JAPAN));
        assertNotEquals(value, new JobName("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new JobName(null, Locale.ROOT));
        assertEquals(JobName.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobOriginatingUserNameSemantics() {
        var value = new JobOriginatingUserName("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new JobOriginatingUserName("text", Locale.JAPAN));
        assertNotEquals(value, new JobOriginatingUserName("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new JobOriginatingUserName(null, Locale.ROOT));
        assertEquals(JobOriginatingUserName.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobPrioritySemantics() {
        var value = new JobPriority(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobPriority(2));
        assertNotEquals(value, new JobPriority(3));
        assertThrows(IllegalArgumentException.class, () -> new JobPriority(-1));
        assertEquals(JobPriority.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobPrioritySupportedSemantics() {
        var value = new JobPrioritySupported(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new JobPrioritySupported(2));
        assertNotEquals(value, new JobPrioritySupported(3));
        assertThrows(IllegalArgumentException.class, () -> new JobPrioritySupported(-1));
        assertEquals(JobPrioritySupported.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void jobSheetsSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (JobSheets value : new JobSheets[] {
                JobSheets.NONE,
                JobSheets.STANDARD}) {
            assertEquals(JobSheets.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void jobStateSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (JobState value : new JobState[] {
                JobState.UNKNOWN,
                JobState.PENDING,
                JobState.PENDING_HELD,
                JobState.PROCESSING,
                JobState.PROCESSING_STOPPED,
                JobState.CANCELED,
                JobState.ABORTED,
                JobState.COMPLETED}) {
            assertEquals(JobState.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void jobStateReasonSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (JobStateReason value : new JobStateReason[] {
                JobStateReason.JOB_INCOMING,
                JobStateReason.JOB_DATA_INSUFFICIENT,
                JobStateReason.DOCUMENT_ACCESS_ERROR,
                JobStateReason.SUBMISSION_INTERRUPTED,
                JobStateReason.JOB_OUTGOING,
                JobStateReason.JOB_HOLD_UNTIL_SPECIFIED,
                JobStateReason.RESOURCES_ARE_NOT_READY,
                JobStateReason.PRINTER_STOPPED_PARTLY,
                JobStateReason.PRINTER_STOPPED,
                JobStateReason.JOB_INTERPRETING,
                JobStateReason.JOB_QUEUED,
                JobStateReason.JOB_TRANSFORMING,
                JobStateReason.JOB_QUEUED_FOR_MARKER,
                JobStateReason.JOB_PRINTING,
                JobStateReason.JOB_CANCELED_BY_USER,
                JobStateReason.JOB_CANCELED_BY_OPERATOR,
                JobStateReason.JOB_CANCELED_AT_DEVICE,
                JobStateReason.ABORTED_BY_SYSTEM,
                JobStateReason.UNSUPPORTED_COMPRESSION,
                JobStateReason.COMPRESSION_ERROR,
                JobStateReason.UNSUPPORTED_DOCUMENT_FORMAT,
                JobStateReason.DOCUMENT_FORMAT_ERROR,
                JobStateReason.PROCESSING_TO_STOP_POINT,
                JobStateReason.SERVICE_OFF_LINE,
                JobStateReason.JOB_COMPLETED_SUCCESSFULLY,
                JobStateReason.JOB_COMPLETED_WITH_WARNINGS,
                JobStateReason.JOB_COMPLETED_WITH_ERRORS,
                JobStateReason.JOB_RESTARTABLE,
                JobStateReason.QUEUED_IN_DEVICE}) {
            assertEquals(JobStateReason.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void mediaNameSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (MediaName value : new MediaName[] {
                MediaName.NA_LETTER_WHITE,
                MediaName.NA_LETTER_TRANSPARENT,
                MediaName.ISO_A4_WHITE,
                MediaName.ISO_A4_TRANSPARENT}) {
            assertEquals(Media.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void mediaSizeNameSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (MediaSizeName value : new MediaSizeName[] {
                MediaSizeName.ISO_A0,
                MediaSizeName.ISO_A1,
                MediaSizeName.ISO_A2,
                MediaSizeName.ISO_A3,
                MediaSizeName.ISO_A4,
                MediaSizeName.ISO_A5,
                MediaSizeName.ISO_A6,
                MediaSizeName.ISO_A7,
                MediaSizeName.ISO_A8,
                MediaSizeName.ISO_A9,
                MediaSizeName.ISO_A10,
                MediaSizeName.ISO_B0,
                MediaSizeName.ISO_B1,
                MediaSizeName.ISO_B2,
                MediaSizeName.ISO_B3,
                MediaSizeName.ISO_B4,
                MediaSizeName.ISO_B5,
                MediaSizeName.ISO_B6,
                MediaSizeName.ISO_B7,
                MediaSizeName.ISO_B8,
                MediaSizeName.ISO_B9,
                MediaSizeName.ISO_B10,
                MediaSizeName.JIS_B0,
                MediaSizeName.JIS_B1,
                MediaSizeName.JIS_B2,
                MediaSizeName.JIS_B3,
                MediaSizeName.JIS_B4,
                MediaSizeName.JIS_B5,
                MediaSizeName.JIS_B6,
                MediaSizeName.JIS_B7,
                MediaSizeName.JIS_B8,
                MediaSizeName.JIS_B9,
                MediaSizeName.JIS_B10,
                MediaSizeName.ISO_C0,
                MediaSizeName.ISO_C1,
                MediaSizeName.ISO_C2,
                MediaSizeName.ISO_C3,
                MediaSizeName.ISO_C4,
                MediaSizeName.ISO_C5,
                MediaSizeName.ISO_C6,
                MediaSizeName.NA_LETTER,
                MediaSizeName.NA_LEGAL,
                MediaSizeName.EXECUTIVE,
                MediaSizeName.LEDGER,
                MediaSizeName.TABLOID,
                MediaSizeName.INVOICE,
                MediaSizeName.FOLIO,
                MediaSizeName.QUARTO,
                MediaSizeName.JAPANESE_POSTCARD,
                MediaSizeName.JAPANESE_DOUBLE_POSTCARD,
                MediaSizeName.A,
                MediaSizeName.B,
                MediaSizeName.C,
                MediaSizeName.D,
                MediaSizeName.E,
                MediaSizeName.ISO_DESIGNATED_LONG,
                MediaSizeName.ITALY_ENVELOPE,
                MediaSizeName.MONARCH_ENVELOPE,
                MediaSizeName.PERSONAL_ENVELOPE,
                MediaSizeName.NA_NUMBER_9_ENVELOPE,
                MediaSizeName.NA_NUMBER_10_ENVELOPE,
                MediaSizeName.NA_NUMBER_11_ENVELOPE,
                MediaSizeName.NA_NUMBER_12_ENVELOPE,
                MediaSizeName.NA_NUMBER_14_ENVELOPE,
                MediaSizeName.NA_6X9_ENVELOPE,
                MediaSizeName.NA_7X9_ENVELOPE,
                MediaSizeName.NA_9X11_ENVELOPE,
                MediaSizeName.NA_9X12_ENVELOPE,
                MediaSizeName.NA_10X13_ENVELOPE,
                MediaSizeName.NA_10X14_ENVELOPE,
                MediaSizeName.NA_10X15_ENVELOPE,
                MediaSizeName.NA_5X7,
                MediaSizeName.NA_8X10}) {
            assertEquals(Media.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void mediaTraySemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (MediaTray value : new MediaTray[] {
                MediaTray.TOP,
                MediaTray.MIDDLE,
                MediaTray.BOTTOM,
                MediaTray.ENVELOPE,
                MediaTray.MANUAL,
                MediaTray.LARGE_CAPACITY,
                MediaTray.MAIN,
                MediaTray.SIDE}) {
            assertEquals(Media.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void multipleDocumentHandlingSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (MultipleDocumentHandling value : new MultipleDocumentHandling[] {
                MultipleDocumentHandling.SINGLE_DOCUMENT,
                MultipleDocumentHandling.SEPARATE_DOCUMENTS_UNCOLLATED_COPIES,
                MultipleDocumentHandling.SEPARATE_DOCUMENTS_COLLATED_COPIES,
                MultipleDocumentHandling.SINGLE_DOCUMENT_NEW_SHEET}) {
            assertEquals(MultipleDocumentHandling.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void numberOfDocumentsSemantics() {
        var value = new NumberOfDocuments(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new NumberOfDocuments(2));
        assertNotEquals(value, new NumberOfDocuments(3));
        assertThrows(IllegalArgumentException.class, () -> new NumberOfDocuments(-1));
        assertEquals(NumberOfDocuments.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void numberOfInterveningJobsSemantics() {
        var value = new NumberOfInterveningJobs(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new NumberOfInterveningJobs(2));
        assertNotEquals(value, new NumberOfInterveningJobs(3));
        assertThrows(IllegalArgumentException.class, () -> new NumberOfInterveningJobs(-1));
        assertEquals(NumberOfInterveningJobs.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void numberUpSemantics() {
        var value = new NumberUp(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new NumberUp(2));
        assertNotEquals(value, new NumberUp(3));
        assertThrows(IllegalArgumentException.class, () -> new NumberUp(-1));
        assertEquals(NumberUp.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void orientationRequestedSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (OrientationRequested value : new OrientationRequested[] {
                OrientationRequested.PORTRAIT,
                OrientationRequested.LANDSCAPE,
                OrientationRequested.REVERSE_LANDSCAPE,
                OrientationRequested.REVERSE_PORTRAIT}) {
            assertEquals(OrientationRequested.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void outputBinSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (OutputBin value : new OutputBin[] {
                OutputBin.TOP,
                OutputBin.MIDDLE,
                OutputBin.BOTTOM,
                OutputBin.SIDE,
                OutputBin.LEFT,
                OutputBin.RIGHT,
                OutputBin.CENTER,
                OutputBin.REAR,
                OutputBin.FACE_UP,
                OutputBin.FACE_DOWN,
                OutputBin.LARGE_CAPACITY}) {
            assertEquals(OutputBin.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void outputDeviceAssignedSemantics() {
        var value = new OutputDeviceAssigned("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new OutputDeviceAssigned("text", Locale.JAPAN));
        assertNotEquals(value, new OutputDeviceAssigned("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new OutputDeviceAssigned(null, Locale.ROOT));
        assertEquals(OutputDeviceAssigned.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void pDLOverrideSupportedSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (PDLOverrideSupported value : new PDLOverrideSupported[] {
                PDLOverrideSupported.NOT_ATTEMPTED,
                PDLOverrideSupported.ATTEMPTED}) {
            assertEquals(PDLOverrideSupported.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void pagesPerMinuteSemantics() {
        var value = new PagesPerMinute(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new PagesPerMinute(2));
        assertNotEquals(value, new PagesPerMinute(3));
        assertThrows(IllegalArgumentException.class, () -> new PagesPerMinute(-1));
        assertEquals(PagesPerMinute.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void pagesPerMinuteColorSemantics() {
        var value = new PagesPerMinuteColor(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new PagesPerMinuteColor(2));
        assertNotEquals(value, new PagesPerMinuteColor(3));
        assertThrows(IllegalArgumentException.class, () -> new PagesPerMinuteColor(-1));
        assertEquals(PagesPerMinuteColor.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void presentationDirectionSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (PresentationDirection value : new PresentationDirection[] {
                PresentationDirection.TOBOTTOM_TORIGHT,
                PresentationDirection.TOBOTTOM_TOLEFT,
                PresentationDirection.TOTOP_TORIGHT,
                PresentationDirection.TOTOP_TOLEFT,
                PresentationDirection.TORIGHT_TOBOTTOM,
                PresentationDirection.TORIGHT_TOTOP,
                PresentationDirection.TOLEFT_TOBOTTOM,
                PresentationDirection.TOLEFT_TOTOP}) {
            assertEquals(PresentationDirection.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void printQualitySemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (PrintQuality value : new PrintQuality[] {
                PrintQuality.DRAFT,
                PrintQuality.NORMAL,
                PrintQuality.HIGH}) {
            assertEquals(PrintQuality.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void printerInfoSemantics() {
        var value = new PrinterInfo("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new PrinterInfo("text", Locale.JAPAN));
        assertNotEquals(value, new PrinterInfo("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new PrinterInfo(null, Locale.ROOT));
        assertEquals(PrinterInfo.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void printerIsAcceptingJobsSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (PrinterIsAcceptingJobs value : new PrinterIsAcceptingJobs[] {
                PrinterIsAcceptingJobs.NOT_ACCEPTING_JOBS,
                PrinterIsAcceptingJobs.ACCEPTING_JOBS}) {
            assertEquals(PrinterIsAcceptingJobs.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void printerLocationSemantics() {
        var value = new PrinterLocation("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new PrinterLocation("text", Locale.JAPAN));
        assertNotEquals(value, new PrinterLocation("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new PrinterLocation(null, Locale.ROOT));
        assertEquals(PrinterLocation.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void printerMakeAndModelSemantics() {
        var value = new PrinterMakeAndModel("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new PrinterMakeAndModel("text", Locale.JAPAN));
        assertNotEquals(value, new PrinterMakeAndModel("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new PrinterMakeAndModel(null, Locale.ROOT));
        assertEquals(PrinterMakeAndModel.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void printerMessageFromOperatorSemantics() {
        var value = new PrinterMessageFromOperator("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new PrinterMessageFromOperator("text", Locale.JAPAN));
        assertNotEquals(value, new PrinterMessageFromOperator("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new PrinterMessageFromOperator(null, Locale.ROOT));
        assertEquals(PrinterMessageFromOperator.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void printerNameSemantics() {
        var value = new PrinterName("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new PrinterName("text", Locale.JAPAN));
        assertNotEquals(value, new PrinterName("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new PrinterName(null, Locale.ROOT));
        assertEquals(PrinterName.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void printerStateSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (PrinterState value : new PrinterState[] {
                PrinterState.UNKNOWN,
                PrinterState.IDLE,
                PrinterState.PROCESSING,
                PrinterState.STOPPED}) {
            assertEquals(PrinterState.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void printerStateReasonSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (PrinterStateReason value : new PrinterStateReason[] {
                PrinterStateReason.OTHER,
                PrinterStateReason.MEDIA_NEEDED,
                PrinterStateReason.MEDIA_JAM,
                PrinterStateReason.MOVING_TO_PAUSED,
                PrinterStateReason.PAUSED,
                PrinterStateReason.SHUTDOWN,
                PrinterStateReason.CONNECTING_TO_DEVICE,
                PrinterStateReason.TIMED_OUT,
                PrinterStateReason.STOPPING,
                PrinterStateReason.STOPPED_PARTLY,
                PrinterStateReason.TONER_LOW,
                PrinterStateReason.TONER_EMPTY,
                PrinterStateReason.SPOOL_AREA_FULL,
                PrinterStateReason.COVER_OPEN,
                PrinterStateReason.INTERLOCK_OPEN,
                PrinterStateReason.DOOR_OPEN,
                PrinterStateReason.INPUT_TRAY_MISSING,
                PrinterStateReason.MEDIA_LOW,
                PrinterStateReason.MEDIA_EMPTY,
                PrinterStateReason.OUTPUT_TRAY_MISSING,
                PrinterStateReason.OUTPUT_AREA_ALMOST_FULL,
                PrinterStateReason.OUTPUT_AREA_FULL,
                PrinterStateReason.MARKER_SUPPLY_LOW,
                PrinterStateReason.MARKER_SUPPLY_EMPTY,
                PrinterStateReason.MARKER_WASTE_ALMOST_FULL,
                PrinterStateReason.MARKER_WASTE_FULL,
                PrinterStateReason.FUSER_OVER_TEMP,
                PrinterStateReason.FUSER_UNDER_TEMP,
                PrinterStateReason.OPC_NEAR_EOL,
                PrinterStateReason.OPC_LIFE_OVER,
                PrinterStateReason.DEVELOPER_LOW,
                PrinterStateReason.DEVELOPER_EMPTY,
                PrinterStateReason.INTERPRETER_RESOURCE_UNAVAILABLE}) {
            assertEquals(PrinterStateReason.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void queuedJobCountSemantics() {
        var value = new QueuedJobCount(2);
        assertEquals(2, value.getValue());
        assertEquals(value, new QueuedJobCount(2));
        assertNotEquals(value, new QueuedJobCount(3));
        assertThrows(IllegalArgumentException.class, () -> new QueuedJobCount(-1));
        assertEquals(QueuedJobCount.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void referenceUriSchemesSupportedSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (ReferenceUriSchemesSupported value : new ReferenceUriSchemesSupported[] {
                ReferenceUriSchemesSupported.FTP,
                ReferenceUriSchemesSupported.HTTP,
                ReferenceUriSchemesSupported.HTTPS,
                ReferenceUriSchemesSupported.GOPHER,
                ReferenceUriSchemesSupported.NEWS,
                ReferenceUriSchemesSupported.NNTP,
                ReferenceUriSchemesSupported.WAIS,
                ReferenceUriSchemesSupported.FILE}) {
            assertEquals(ReferenceUriSchemesSupported.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void requestingUserNameSemantics() {
        var value = new RequestingUserName("text", Locale.JAPAN);
        assertEquals("text", value.getValue());
        assertEquals(Locale.JAPAN, value.getLocale());
        assertEquals(value, new RequestingUserName("text", Locale.JAPAN));
        assertNotEquals(value, new RequestingUserName("text", Locale.UK));
        assertThrows(NullPointerException.class, () -> new RequestingUserName(null, Locale.ROOT));
        assertEquals(RequestingUserName.class, value.getCategory());
        assertFalse(value.getName().isEmpty());
    }

    @Test
    void severitySemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (Severity value : new Severity[] {
                Severity.REPORT,
                Severity.WARNING,
                Severity.ERROR}) {
            assertEquals(Severity.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void sheetCollateSemantics() {
        var codes = new java.util.HashSet<Integer>();
        for (SheetCollate value : new SheetCollate[] {
                SheetCollate.UNCOLLATED,
                SheetCollate.COLLATED}) {
            assertEquals(SheetCollate.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }

    @Test
    void sidesSemantics() {
        var codes = new java.util.HashSet<Integer>();
        assertSame(Sides.TWO_SIDED_LONG_EDGE, Sides.DUPLEX);
        assertSame(Sides.TWO_SIDED_SHORT_EDGE, Sides.TUMBLE);
        for (Sides value : new Sides[] {
                Sides.ONE_SIDED,
                Sides.TWO_SIDED_LONG_EDGE,
                Sides.TWO_SIDED_SHORT_EDGE}) {
            assertEquals(Sides.class, value.getCategory());
            assertFalse(value.getName().isEmpty());
            assertFalse(value.toString().isEmpty());
            assertTrue(codes.add(value.getValue()), value.toString());
        }
    }
}
