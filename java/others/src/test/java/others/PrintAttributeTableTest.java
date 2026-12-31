// SPDX-License-Identifier: Apache-2.0

package others;

import javax.print.attribute.EnumSyntax;
import javax.print.attribute.standard.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class PrintAttributeTableTest {
    private static void verify(String[] names, EnumSyntax[] values, int offset) {
        assertEquals(names.length, values.length);
        int defined = 0;
        for (int index = 0; index < values.length; index++) {
            EnumSyntax value = values[index];
            if (value == null) {
                assertNull(names[index]);
                continue;
            }
            defined++;
            assertEquals(index + offset, value.getValue());
            assertEquals(names[index], value.toString());
            assertFalse(names[index].isBlank());
        }
        assertTrue(defined > 0);
    }

    @Test
    void compressionNamesMatchNumericValues() {
        class Attribute extends Compression {
            Attribute() {
                super(NONE.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(NONE.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void copiesEqualityUsesValueAndCategory() {
        Copies attribute = new Copies(2);
        assertTrue(attribute.equals(new Copies(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(Copies.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void copiesSupportedEqualityUsesValueAndCategory() {
        CopiesSupported attribute = new CopiesSupported(2, 4);
        assertTrue(attribute.equals(new CopiesSupported(2, 4)));
        assertFalse(attribute.equals("sample"));
        assertEquals(CopiesSupported.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void dateTimeAtCompletedEqualityUsesValueAndCategory() {
        DateTimeAtCompleted attribute = new DateTimeAtCompleted(new java.util.Date(1000));
        assertTrue(attribute.equals(new DateTimeAtCompleted(new java.util.Date(1000))));
        assertFalse(attribute.equals("sample"));
        assertEquals(DateTimeAtCompleted.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void dateTimeAtCreationEqualityUsesValueAndCategory() {
        DateTimeAtCreation attribute = new DateTimeAtCreation(new java.util.Date(1000));
        assertTrue(attribute.equals(new DateTimeAtCreation(new java.util.Date(1000))));
        assertFalse(attribute.equals("sample"));
        assertEquals(DateTimeAtCreation.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void dateTimeAtProcessingEqualityUsesValueAndCategory() {
        DateTimeAtProcessing attribute = new DateTimeAtProcessing(new java.util.Date(1000));
        assertTrue(attribute.equals(new DateTimeAtProcessing(new java.util.Date(1000))));
        assertFalse(attribute.equals("sample"));
        assertEquals(DateTimeAtProcessing.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void destinationEqualityUsesValueAndCategory() {
        Destination attribute = new Destination(java.net.URI.create("ipp://example.org/printer"));
        assertTrue(attribute.equals(new Destination(java.net.URI.create("ipp://example.org/printer"))));
        assertFalse(attribute.equals("sample"));
        assertEquals(Destination.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void documentNameEqualityUsesValueAndCategory() {
        DocumentName attribute = new DocumentName("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new DocumentName("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(DocumentName.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void finishingsNamesMatchNumericValues() {
        class Attribute extends Finishings {
            Attribute() {
                super(NONE.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(NONE.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void jobHoldUntilEqualityUsesValueAndCategory() {
        JobHoldUntil attribute = new JobHoldUntil(new java.util.Date(1000));
        assertTrue(attribute.equals(new JobHoldUntil(new java.util.Date(1000))));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobHoldUntil.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobImpressionsEqualityUsesValueAndCategory() {
        JobImpressions attribute = new JobImpressions(2);
        assertTrue(attribute.equals(new JobImpressions(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobImpressions.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobImpressionsCompletedEqualityUsesValueAndCategory() {
        JobImpressionsCompleted attribute = new JobImpressionsCompleted(2);
        assertTrue(attribute.equals(new JobImpressionsCompleted(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobImpressionsCompleted.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobImpressionsSupportedEqualityUsesValueAndCategory() {
        JobImpressionsSupported attribute = new JobImpressionsSupported(2, 4);
        assertTrue(attribute.equals(new JobImpressionsSupported(2, 4)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobImpressionsSupported.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobKOctetsEqualityUsesValueAndCategory() {
        JobKOctets attribute = new JobKOctets(2);
        assertTrue(attribute.equals(new JobKOctets(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobKOctets.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobKOctetsProcessedEqualityUsesValueAndCategory() {
        JobKOctetsProcessed attribute = new JobKOctetsProcessed(2);
        assertTrue(attribute.equals(new JobKOctetsProcessed(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobKOctetsProcessed.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobKOctetsSupportedEqualityUsesValueAndCategory() {
        JobKOctetsSupported attribute = new JobKOctetsSupported(2, 4);
        assertTrue(attribute.equals(new JobKOctetsSupported(2, 4)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobKOctetsSupported.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobMediaSheetsEqualityUsesValueAndCategory() {
        JobMediaSheets attribute = new JobMediaSheets(2);
        assertTrue(attribute.equals(new JobMediaSheets(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobMediaSheets.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobMediaSheetsCompletedEqualityUsesValueAndCategory() {
        JobMediaSheetsCompleted attribute = new JobMediaSheetsCompleted(2);
        assertTrue(attribute.equals(new JobMediaSheetsCompleted(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobMediaSheetsCompleted.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobMediaSheetsSupportedEqualityUsesValueAndCategory() {
        JobMediaSheetsSupported attribute = new JobMediaSheetsSupported(2, 4);
        assertTrue(attribute.equals(new JobMediaSheetsSupported(2, 4)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobMediaSheetsSupported.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobMessageFromOperatorEqualityUsesValueAndCategory() {
        JobMessageFromOperator attribute = new JobMessageFromOperator("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new JobMessageFromOperator("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobMessageFromOperator.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobNameEqualityUsesValueAndCategory() {
        JobName attribute = new JobName("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new JobName("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobName.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobOriginatingUserNameEqualityUsesValueAndCategory() {
        JobOriginatingUserName attribute = new JobOriginatingUserName("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new JobOriginatingUserName("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobOriginatingUserName.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobPriorityEqualityUsesValueAndCategory() {
        JobPriority attribute = new JobPriority(2);
        assertTrue(attribute.equals(new JobPriority(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobPriority.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobPrioritySupportedEqualityUsesValueAndCategory() {
        JobPrioritySupported attribute = new JobPrioritySupported(2);
        assertTrue(attribute.equals(new JobPrioritySupported(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(JobPrioritySupported.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void jobSheetsNamesMatchNumericValues() {
        class Attribute extends JobSheets {
            Attribute() {
                super(NONE.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(NONE.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void jobStateNamesMatchNumericValues() {
        class Attribute extends JobState {
            Attribute() {
                super(UNKNOWN.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(UNKNOWN.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void jobStateReasonNamesMatchNumericValues() {
        class Attribute extends JobStateReason {
            Attribute() {
                super(JOB_INCOMING.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(JOB_INCOMING.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void mediaNameNamesMatchNumericValues() {
        class Attribute extends MediaName {
            Attribute() {
                super(NA_LETTER_WHITE.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(NA_LETTER_WHITE.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void mediaSizeNameNamesMatchNumericValues() {
        class Attribute extends MediaSizeName {
            Attribute() {
                super(ISO_A0.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(ISO_A0.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void mediaTrayNamesMatchNumericValues() {
        class Attribute extends MediaTray {
            Attribute() {
                super(TOP.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(TOP.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void multipleDocumentHandlingNamesMatchNumericValues() {
        class Attribute extends MultipleDocumentHandling {
            Attribute() {
                super(SINGLE_DOCUMENT.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(SINGLE_DOCUMENT.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void numberOfDocumentsEqualityUsesValueAndCategory() {
        NumberOfDocuments attribute = new NumberOfDocuments(2);
        assertTrue(attribute.equals(new NumberOfDocuments(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(NumberOfDocuments.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void numberOfInterveningJobsEqualityUsesValueAndCategory() {
        NumberOfInterveningJobs attribute = new NumberOfInterveningJobs(2);
        assertTrue(attribute.equals(new NumberOfInterveningJobs(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(NumberOfInterveningJobs.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void numberUpEqualityUsesValueAndCategory() {
        NumberUp attribute = new NumberUp(2);
        assertTrue(attribute.equals(new NumberUp(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(NumberUp.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void numberUpSupportedEqualityUsesValueAndCategory() {
        NumberUpSupported attribute = new NumberUpSupported(2, 4);
        assertTrue(attribute.equals(new NumberUpSupported(2, 4)));
        assertFalse(attribute.equals("sample"));
        assertEquals(NumberUpSupported.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void outputDeviceAssignedEqualityUsesValueAndCategory() {
        OutputDeviceAssigned attribute = new OutputDeviceAssigned("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new OutputDeviceAssigned("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(OutputDeviceAssigned.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void pDLOverrideSupportedNamesMatchNumericValues() {
        class Attribute extends PDLOverrideSupported {
            Attribute() {
                super(NOT_ATTEMPTED.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(NOT_ATTEMPTED.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void pagesPerMinuteEqualityUsesValueAndCategory() {
        PagesPerMinute attribute = new PagesPerMinute(2);
        assertTrue(attribute.equals(new PagesPerMinute(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PagesPerMinute.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void pagesPerMinuteColorEqualityUsesValueAndCategory() {
        PagesPerMinuteColor attribute = new PagesPerMinuteColor(2);
        assertTrue(attribute.equals(new PagesPerMinuteColor(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PagesPerMinuteColor.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printQualityNamesMatchNumericValues() {
        class Attribute extends PrintQuality {
            Attribute() {
                super(DRAFT.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(DRAFT.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void printerInfoEqualityUsesValueAndCategory() {
        PrinterInfo attribute = new PrinterInfo("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new PrinterInfo("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterInfo.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerLocationEqualityUsesValueAndCategory() {
        PrinterLocation attribute = new PrinterLocation("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new PrinterLocation("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterLocation.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerMakeAndModelEqualityUsesValueAndCategory() {
        PrinterMakeAndModel attribute = new PrinterMakeAndModel("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new PrinterMakeAndModel("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterMakeAndModel.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerMessageFromOperatorEqualityUsesValueAndCategory() {
        PrinterMessageFromOperator attribute = new PrinterMessageFromOperator("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new PrinterMessageFromOperator("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterMessageFromOperator.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerMoreInfoEqualityUsesValueAndCategory() {
        PrinterMoreInfo attribute = new PrinterMoreInfo(java.net.URI.create("ipp://example.org/printer"));
        assertTrue(attribute.equals(new PrinterMoreInfo(java.net.URI.create("ipp://example.org/printer"))));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterMoreInfo.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerMoreInfoManufacturerEqualityUsesValueAndCategory() {
        PrinterMoreInfoManufacturer attribute = new PrinterMoreInfoManufacturer(java.net.URI.create("ipp://example.org/printer"));
        assertTrue(attribute.equals(new PrinterMoreInfoManufacturer(java.net.URI.create("ipp://example.org/printer"))));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterMoreInfoManufacturer.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerNameEqualityUsesValueAndCategory() {
        PrinterName attribute = new PrinterName("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new PrinterName("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterName.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerResolutionEqualityUsesValueAndCategory() {
        PrinterResolution attribute = new PrinterResolution(300, 600, PrinterResolution.DPI);
        assertTrue(attribute.equals(new PrinterResolution(300, 600, PrinterResolution.DPI)));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterResolution.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void printerStateReasonNamesMatchNumericValues() {
        class Attribute extends PrinterStateReason {
            Attribute() {
                super(OTHER.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(OTHER.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void printerURIEqualityUsesValueAndCategory() {
        PrinterURI attribute = new PrinterURI(java.net.URI.create("ipp://example.org/printer"));
        assertTrue(attribute.equals(new PrinterURI(java.net.URI.create("ipp://example.org/printer"))));
        assertFalse(attribute.equals("sample"));
        assertEquals(PrinterURI.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void queuedJobCountEqualityUsesValueAndCategory() {
        QueuedJobCount attribute = new QueuedJobCount(2);
        assertTrue(attribute.equals(new QueuedJobCount(2)));
        assertFalse(attribute.equals("sample"));
        assertEquals(QueuedJobCount.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }

    @Test
    void referenceUriSchemesSupportedNamesMatchNumericValues() {
        class Attribute extends ReferenceUriSchemesSupported {
            Attribute() {
                super(FTP.getValue());
            }

            void verifyTable() {
                verify(getStringTable(), getEnumValueTable(), getOffset());
                assertEquals(FTP.toString(), toString());
            }
        }
        new Attribute().verifyTable();
    }

    @Test
    void requestingUserNameEqualityUsesValueAndCategory() {
        RequestingUserName attribute = new RequestingUserName("sample", java.util.Locale.ROOT);
        assertTrue(attribute.equals(new RequestingUserName("sample", java.util.Locale.ROOT)));
        assertFalse(attribute.equals("sample"));
        assertEquals(RequestingUserName.class, attribute.getCategory());
        assertFalse(attribute.getName().isEmpty());
    }
}
