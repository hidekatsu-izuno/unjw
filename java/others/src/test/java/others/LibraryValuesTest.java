// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class LibraryValuesTest {

    @Test
    void checkBoolean() throws Exception {
        assertEquals(boolean.class, java.lang.Boolean.TYPE);
    }

    @Test
    void checkByte() throws Exception {
        assertEquals(byte.class, java.lang.Byte.TYPE);
    }

    @Test
    void checkCharacter() throws Exception {
        assertEquals(char.class, java.lang.Character.TYPE);
    }

    @Test
    void java_lang_Double() throws Exception {
        assertEquals(double.class, java.lang.Double.TYPE);
    }

    @Test
    void java_lang_Float() throws Exception {
        assertEquals(float.class, java.lang.Float.TYPE);
    }

    @Test
    void checkShort() throws Exception {
        assertEquals(short.class, java.lang.Short.TYPE);
    }

    @Test
    void checkVoid() throws Exception {
        assertEquals(void.class, java.lang.Void.TYPE);
    }

    @Test
    void checkTypePathComponent() throws Exception {
        assertEquals("INNER_TYPE", java.lang.classfile.TypeAnnotation.TypePathComponent.INNER_TYPE.typePathKind().name());
    }

    @Test
    void checkConstantDescs() throws Exception {
        assertEquals("MethodHandleDesc[STATIC/MethodHandles::classDataAt(MethodHandles$Lookup,String,Class,int)Object]", java.lang.constant.ConstantDescs.BSM_CLASS_DATA_AT.toString());
    }

    @Test
    void checkBigDecimal() throws Exception {
        assertEquals("2", java.math.BigDecimal.TWO.toString());
    }

    @Test
    void checkCookiePolicy() throws Exception {
        assertEquals(false, java.net.CookiePolicy.ACCEPT_ORIGINAL_SERVER.shouldAccept(java.net.URI.create("https://example.org"), new java.net.HttpCookie("id", "42")));
    }

    @Test
    void checkMGF1ParameterSpec() throws Exception {
        assertEquals("SHA-224", java.security.spec.MGF1ParameterSpec.SHA224.getDigestAlgorithm());
        assertEquals("SHA-384", java.security.spec.MGF1ParameterSpec.SHA384.getDigestAlgorithm());
        assertEquals("SHA-512", java.security.spec.MGF1ParameterSpec.SHA512.getDigestAlgorithm());
        assertEquals("SHA-512/224", java.security.spec.MGF1ParameterSpec.SHA512_224.getDigestAlgorithm());
        assertEquals("SHA-512/256", java.security.spec.MGF1ParameterSpec.SHA512_256.getDigestAlgorithm());
        assertEquals("SHA3-224", java.security.spec.MGF1ParameterSpec.SHA3_224.getDigestAlgorithm());
        assertEquals("SHA3-256", java.security.spec.MGF1ParameterSpec.SHA3_256.getDigestAlgorithm());
        assertEquals("SHA3-384", java.security.spec.MGF1ParameterSpec.SHA3_384.getDigestAlgorithm());
        assertEquals("SHA3-512", java.security.spec.MGF1ParameterSpec.SHA3_512.getDigestAlgorithm());
    }

    @Test
    void checkNamedParameterSpec() throws Exception {
        assertEquals("X448", java.security.spec.NamedParameterSpec.X448.getName());
        assertEquals("Ed448", java.security.spec.NamedParameterSpec.ED448.getName());
        assertEquals("ML-DSA-65", java.security.spec.NamedParameterSpec.ML_DSA_65.getName());
        assertEquals("ML-DSA-87", java.security.spec.NamedParameterSpec.ML_DSA_87.getName());
        assertEquals("ML-KEM-512", java.security.spec.NamedParameterSpec.ML_KEM_512.getName());
        assertEquals("ML-KEM-768", java.security.spec.NamedParameterSpec.ML_KEM_768.getName());
    }

    @Test
    void checkField() throws Exception {
        assertEquals("java.text.DateFormat$Field(era)", java.text.DateFormat.Field.ERA.toString());
        assertEquals("java.text.DateFormat$Field(month)", java.text.DateFormat.Field.MONTH.toString());
        assertEquals("java.text.DateFormat$Field(day of month)", java.text.DateFormat.Field.DAY_OF_MONTH.toString());
        assertEquals("java.text.DateFormat$Field(hour of day 1)", java.text.DateFormat.Field.HOUR_OF_DAY1.toString());
        assertEquals("java.text.DateFormat$Field(hour of day)", java.text.DateFormat.Field.HOUR_OF_DAY0.toString());
        assertEquals("java.text.DateFormat$Field(minute)", java.text.DateFormat.Field.MINUTE.toString());
        assertEquals("java.text.DateFormat$Field(second)", java.text.DateFormat.Field.SECOND.toString());
        assertEquals("java.text.DateFormat$Field(millisecond)", java.text.DateFormat.Field.MILLISECOND.toString());
        assertEquals("java.text.DateFormat$Field(day of week)", java.text.DateFormat.Field.DAY_OF_WEEK.toString());
        assertEquals("java.text.DateFormat$Field(day of year)", java.text.DateFormat.Field.DAY_OF_YEAR.toString());
        assertEquals("java.text.DateFormat$Field(day of week in month)", java.text.DateFormat.Field.DAY_OF_WEEK_IN_MONTH.toString());
        assertEquals("java.text.DateFormat$Field(week of year)", java.text.DateFormat.Field.WEEK_OF_YEAR.toString());
        assertEquals("java.text.DateFormat$Field(week of month)", java.text.DateFormat.Field.WEEK_OF_MONTH.toString());
        assertEquals("java.text.DateFormat$Field(am pm)", java.text.DateFormat.Field.AM_PM.toString());
        assertEquals("java.text.DateFormat$Field(hour 1)", java.text.DateFormat.Field.HOUR1.toString());
        assertEquals("java.text.DateFormat$Field(hour)", java.text.DateFormat.Field.HOUR0.toString());
        assertEquals("java.text.DateFormat$Field(time zone)", java.text.DateFormat.Field.TIME_ZONE.toString());
    }

    @Test
    void checkJapaneseEra() throws Exception {
        assertEquals("Taisho", java.time.chrono.JapaneseEra.TAISHO.toString());
        assertEquals("Reiwa", java.time.chrono.JapaneseEra.REIWA.toString());
    }

    @Test
    void checkLocale() throws Exception {
        assertEquals("ko", java.util.Locale.KOREAN.toString());
    }

    @Test
    void checkName() throws Exception {
        assertEquals("Signature-Version", java.util.jar.Attributes.Name.SIGNATURE_VERSION.toString());
        assertEquals("Content-Type", java.util.jar.Attributes.Name.CONTENT_TYPE.toString());
        assertEquals("Sealed", java.util.jar.Attributes.Name.SEALED.toString());
        assertEquals("Extension-List", java.util.jar.Attributes.Name.EXTENSION_LIST.toString());
        assertEquals("Extension-Name", java.util.jar.Attributes.Name.EXTENSION_NAME.toString());
        assertEquals("Extension-Installation", java.util.jar.Attributes.Name.EXTENSION_INSTALLATION.toString());
        assertEquals("Implementation-Title", java.util.jar.Attributes.Name.IMPLEMENTATION_TITLE.toString());
        assertEquals("Implementation-Version", java.util.jar.Attributes.Name.IMPLEMENTATION_VERSION.toString());
        assertEquals("Implementation-Vendor", java.util.jar.Attributes.Name.IMPLEMENTATION_VENDOR.toString());
        assertEquals("Implementation-Vendor-Id", java.util.jar.Attributes.Name.IMPLEMENTATION_VENDOR_ID.toString());
        assertEquals("Specification-Title", java.util.jar.Attributes.Name.SPECIFICATION_TITLE.toString());
        assertEquals("Specification-Version", java.util.jar.Attributes.Name.SPECIFICATION_VERSION.toString());
        assertEquals("Specification-Vendor", java.util.jar.Attributes.Name.SPECIFICATION_VENDOR.toString());
        assertEquals("Multi-Release", java.util.jar.Attributes.Name.MULTI_RELEASE.toString());
    }

    @Test
    void checkMediaType() throws Exception {
        assertEquals("iso-4a0", java.awt.PageAttributes.MediaType.ISO_4A0.toString());
        assertEquals("iso-2a0", java.awt.PageAttributes.MediaType.ISO_2A0.toString());
        assertEquals("iso-a0", java.awt.PageAttributes.MediaType.ISO_A0.toString());
        assertEquals("iso-a1", java.awt.PageAttributes.MediaType.ISO_A1.toString());
        assertEquals("iso-a2", java.awt.PageAttributes.MediaType.ISO_A2.toString());
        assertEquals("iso-a3", java.awt.PageAttributes.MediaType.ISO_A3.toString());
        assertEquals("iso-a5", java.awt.PageAttributes.MediaType.ISO_A5.toString());
        assertEquals("iso-a6", java.awt.PageAttributes.MediaType.ISO_A6.toString());
        assertEquals("iso-a7", java.awt.PageAttributes.MediaType.ISO_A7.toString());
        assertEquals("iso-a8", java.awt.PageAttributes.MediaType.ISO_A8.toString());
        assertEquals("iso-a9", java.awt.PageAttributes.MediaType.ISO_A9.toString());
        assertEquals("iso-a10", java.awt.PageAttributes.MediaType.ISO_A10.toString());
        assertEquals("iso-b0", java.awt.PageAttributes.MediaType.ISO_B0.toString());
        assertEquals("iso-b1", java.awt.PageAttributes.MediaType.ISO_B1.toString());
        assertEquals("iso-b2", java.awt.PageAttributes.MediaType.ISO_B2.toString());
        assertEquals("iso-b3", java.awt.PageAttributes.MediaType.ISO_B3.toString());
        assertEquals("iso-b4", java.awt.PageAttributes.MediaType.ISO_B4.toString());
        assertEquals("iso-b5", java.awt.PageAttributes.MediaType.ISO_B5.toString());
        assertEquals("iso-b6", java.awt.PageAttributes.MediaType.ISO_B6.toString());
        assertEquals("iso-b7", java.awt.PageAttributes.MediaType.ISO_B7.toString());
        assertEquals("iso-b8", java.awt.PageAttributes.MediaType.ISO_B8.toString());
        assertEquals("iso-b9", java.awt.PageAttributes.MediaType.ISO_B9.toString());
        assertEquals("iso-b10", java.awt.PageAttributes.MediaType.ISO_B10.toString());
        assertEquals("jis-b0", java.awt.PageAttributes.MediaType.JIS_B0.toString());
        assertEquals("jis-b1", java.awt.PageAttributes.MediaType.JIS_B1.toString());
        assertEquals("jis-b2", java.awt.PageAttributes.MediaType.JIS_B2.toString());
        assertEquals("jis-b3", java.awt.PageAttributes.MediaType.JIS_B3.toString());
        assertEquals("jis-b4", java.awt.PageAttributes.MediaType.JIS_B4.toString());
        assertEquals("jis-b5", java.awt.PageAttributes.MediaType.JIS_B5.toString());
        assertEquals("jis-b6", java.awt.PageAttributes.MediaType.JIS_B6.toString());
    }

    @Test
    void checkMediaType18() throws Exception {
        assertEquals("jis-b7", java.awt.PageAttributes.MediaType.JIS_B7.toString());
        assertEquals("jis-b8", java.awt.PageAttributes.MediaType.JIS_B8.toString());
        assertEquals("jis-b9", java.awt.PageAttributes.MediaType.JIS_B9.toString());
        assertEquals("jis-b10", java.awt.PageAttributes.MediaType.JIS_B10.toString());
        assertEquals("iso-c0", java.awt.PageAttributes.MediaType.ISO_C0.toString());
        assertEquals("iso-c1", java.awt.PageAttributes.MediaType.ISO_C1.toString());
        assertEquals("iso-c2", java.awt.PageAttributes.MediaType.ISO_C2.toString());
        assertEquals("iso-c3", java.awt.PageAttributes.MediaType.ISO_C3.toString());
        assertEquals("iso-c4", java.awt.PageAttributes.MediaType.ISO_C4.toString());
        assertEquals("iso-c5", java.awt.PageAttributes.MediaType.ISO_C5.toString());
        assertEquals("iso-c6", java.awt.PageAttributes.MediaType.ISO_C6.toString());
        assertEquals("iso-c7", java.awt.PageAttributes.MediaType.ISO_C7.toString());
        assertEquals("iso-c8", java.awt.PageAttributes.MediaType.ISO_C8.toString());
        assertEquals("iso-c9", java.awt.PageAttributes.MediaType.ISO_C9.toString());
        assertEquals("iso-c10", java.awt.PageAttributes.MediaType.ISO_C10.toString());
        assertEquals("iso-designated-long", java.awt.PageAttributes.MediaType.ISO_DESIGNATED_LONG.toString());
        assertEquals("executive", java.awt.PageAttributes.MediaType.EXECUTIVE.toString());
        assertEquals("folio", java.awt.PageAttributes.MediaType.FOLIO.toString());
        assertEquals("invoice", java.awt.PageAttributes.MediaType.INVOICE.toString());
        assertEquals("ledger", java.awt.PageAttributes.MediaType.LEDGER.toString());
        assertEquals("na-legal", java.awt.PageAttributes.MediaType.NA_LEGAL.toString());
        assertEquals("quarto", java.awt.PageAttributes.MediaType.QUARTO.toString());
        assertEquals("a", java.awt.PageAttributes.MediaType.A.toString());
        assertEquals("b", java.awt.PageAttributes.MediaType.B.toString());
        assertEquals("c", java.awt.PageAttributes.MediaType.C.toString());
        assertEquals("d", java.awt.PageAttributes.MediaType.D.toString());
        assertEquals("e", java.awt.PageAttributes.MediaType.E.toString());
        assertEquals("na-10x15-envelope", java.awt.PageAttributes.MediaType.NA_10X15_ENVELOPE.toString());
        assertEquals("na-10x14-envelope", java.awt.PageAttributes.MediaType.NA_10X14_ENVELOPE.toString());
        assertEquals("na-10x13-envelope", java.awt.PageAttributes.MediaType.NA_10X13_ENVELOPE.toString());
    }

    @Test
    void checkMediaType19() throws Exception {
        assertEquals("na-9x12-envelope", java.awt.PageAttributes.MediaType.NA_9X12_ENVELOPE.toString());
        assertEquals("na-9x11-envelope", java.awt.PageAttributes.MediaType.NA_9X11_ENVELOPE.toString());
        assertEquals("na-7x9-envelope", java.awt.PageAttributes.MediaType.NA_7X9_ENVELOPE.toString());
        assertEquals("na-6x9-envelope", java.awt.PageAttributes.MediaType.NA_6X9_ENVELOPE.toString());
        assertEquals("na-number-9-envelope", java.awt.PageAttributes.MediaType.NA_NUMBER_9_ENVELOPE.toString());
        assertEquals("na-number-11-envelope", java.awt.PageAttributes.MediaType.NA_NUMBER_11_ENVELOPE.toString());
        assertEquals("na-number-12-envelope", java.awt.PageAttributes.MediaType.NA_NUMBER_12_ENVELOPE.toString());
        assertEquals("na-number-14-envelope", java.awt.PageAttributes.MediaType.NA_NUMBER_14_ENVELOPE.toString());
        assertEquals("invite-envelope", java.awt.PageAttributes.MediaType.INVITE_ENVELOPE.toString());
        assertEquals("italy-envelope", java.awt.PageAttributes.MediaType.ITALY_ENVELOPE.toString());
        assertEquals("monarch-envelope", java.awt.PageAttributes.MediaType.MONARCH_ENVELOPE.toString());
        assertEquals("personal-envelope", java.awt.PageAttributes.MediaType.PERSONAL_ENVELOPE.toString());
        assertEquals("iso-a0", java.awt.PageAttributes.MediaType.A0.toString());
        assertEquals("iso-a1", java.awt.PageAttributes.MediaType.A1.toString());
        assertEquals("iso-a2", java.awt.PageAttributes.MediaType.A2.toString());
        assertEquals("iso-a3", java.awt.PageAttributes.MediaType.A3.toString());
        assertEquals("iso-a5", java.awt.PageAttributes.MediaType.A5.toString());
        assertEquals("iso-a6", java.awt.PageAttributes.MediaType.A6.toString());
        assertEquals("iso-a7", java.awt.PageAttributes.MediaType.A7.toString());
        assertEquals("iso-a8", java.awt.PageAttributes.MediaType.A8.toString());
        assertEquals("iso-a9", java.awt.PageAttributes.MediaType.A9.toString());
        assertEquals("iso-a10", java.awt.PageAttributes.MediaType.A10.toString());
        assertEquals("iso-b0", java.awt.PageAttributes.MediaType.B0.toString());
        assertEquals("iso-b1", java.awt.PageAttributes.MediaType.B1.toString());
        assertEquals("iso-b2", java.awt.PageAttributes.MediaType.B2.toString());
        assertEquals("iso-b3", java.awt.PageAttributes.MediaType.B3.toString());
        assertEquals("iso-b4", java.awt.PageAttributes.MediaType.B4.toString());
        assertEquals("iso-b4", java.awt.PageAttributes.MediaType.ISO_B4_ENVELOPE.toString());
        assertEquals("iso-b5", java.awt.PageAttributes.MediaType.ISO_B5_ENVELOPE.toString());
        assertEquals("iso-b6", java.awt.PageAttributes.MediaType.B6.toString());
    }

    @Test
    void checkMediaType20() throws Exception {
        assertEquals("iso-b7", java.awt.PageAttributes.MediaType.B7.toString());
        assertEquals("iso-b8", java.awt.PageAttributes.MediaType.B8.toString());
        assertEquals("iso-b9", java.awt.PageAttributes.MediaType.B9.toString());
        assertEquals("iso-b10", java.awt.PageAttributes.MediaType.B10.toString());
        assertEquals("iso-c0", java.awt.PageAttributes.MediaType.C0.toString());
        assertEquals("iso-c0", java.awt.PageAttributes.MediaType.ISO_C0_ENVELOPE.toString());
        assertEquals("iso-c1", java.awt.PageAttributes.MediaType.C1.toString());
        assertEquals("iso-c1", java.awt.PageAttributes.MediaType.ISO_C1_ENVELOPE.toString());
        assertEquals("iso-c2", java.awt.PageAttributes.MediaType.C2.toString());
        assertEquals("iso-c2", java.awt.PageAttributes.MediaType.ISO_C2_ENVELOPE.toString());
        assertEquals("iso-c3", java.awt.PageAttributes.MediaType.C3.toString());
        assertEquals("iso-c3", java.awt.PageAttributes.MediaType.ISO_C3_ENVELOPE.toString());
        assertEquals("iso-c5", java.awt.PageAttributes.MediaType.C5.toString());
        assertEquals("iso-c5", java.awt.PageAttributes.MediaType.ISO_C5_ENVELOPE.toString());
        assertEquals("iso-c6", java.awt.PageAttributes.MediaType.C6.toString());
        assertEquals("iso-c6", java.awt.PageAttributes.MediaType.ISO_C6_ENVELOPE.toString());
        assertEquals("iso-c7", java.awt.PageAttributes.MediaType.C7.toString());
        assertEquals("iso-c7", java.awt.PageAttributes.MediaType.ISO_C7_ENVELOPE.toString());
        assertEquals("iso-c8", java.awt.PageAttributes.MediaType.C8.toString());
        assertEquals("iso-c8", java.awt.PageAttributes.MediaType.ISO_C8_ENVELOPE.toString());
        assertEquals("iso-c9", java.awt.PageAttributes.MediaType.C9.toString());
        assertEquals("iso-c9", java.awt.PageAttributes.MediaType.ISO_C9_ENVELOPE.toString());
        assertEquals("iso-c10", java.awt.PageAttributes.MediaType.C10.toString());
        assertEquals("iso-c10", java.awt.PageAttributes.MediaType.ISO_C10_ENVELOPE.toString());
        assertEquals("iso-designated-long", java.awt.PageAttributes.MediaType.ISO_DESIGNATED_LONG_ENVELOPE.toString());
        assertEquals("invoice", java.awt.PageAttributes.MediaType.STATEMENT.toString());
        assertEquals("ledger", java.awt.PageAttributes.MediaType.TABLOID.toString());
        assertEquals("na-legal", java.awt.PageAttributes.MediaType.LEGAL.toString());
        assertEquals("na-10x15-envelope", java.awt.PageAttributes.MediaType.ENV_10X15.toString());
        assertEquals("na-10x14-envelope", java.awt.PageAttributes.MediaType.ENV_10X14.toString());
    }

    @Test
    void checkMediaType21() throws Exception {
        assertEquals("na-10x13-envelope", java.awt.PageAttributes.MediaType.ENV_10X13.toString());
        assertEquals("na-9x12-envelope", java.awt.PageAttributes.MediaType.ENV_9X12.toString());
        assertEquals("na-9x11-envelope", java.awt.PageAttributes.MediaType.ENV_9X11.toString());
        assertEquals("na-7x9-envelope", java.awt.PageAttributes.MediaType.ENV_7X9.toString());
        assertEquals("na-6x9-envelope", java.awt.PageAttributes.MediaType.ENV_6X9.toString());
        assertEquals("na-number-9-envelope", java.awt.PageAttributes.MediaType.ENV_9.toString());
        assertEquals("na-number-11-envelope", java.awt.PageAttributes.MediaType.ENV_11.toString());
        assertEquals("na-number-12-envelope", java.awt.PageAttributes.MediaType.ENV_12.toString());
        assertEquals("na-number-14-envelope", java.awt.PageAttributes.MediaType.ENV_14.toString());
        assertEquals("invite-envelope", java.awt.PageAttributes.MediaType.ENV_INVITE.toString());
        assertEquals("italy-envelope", java.awt.PageAttributes.MediaType.ENV_ITALY.toString());
        assertEquals("monarch-envelope", java.awt.PageAttributes.MediaType.ENV_MONARCH.toString());
        assertEquals("invite-envelope", java.awt.PageAttributes.MediaType.INVITE.toString());
        assertEquals("italy-envelope", java.awt.PageAttributes.MediaType.ITALY.toString());
        assertEquals("monarch-envelope", java.awt.PageAttributes.MediaType.MONARCH.toString());
    }

    @Test
    void checkRenderingHints() throws Exception {
        assertEquals("Dithered rendering mode", java.awt.RenderingHints.VALUE_DITHER_ENABLE.toString());
        assertEquals("Fastest alpha blending methods", java.awt.RenderingHints.VALUE_ALPHA_INTERPOLATION_SPEED.toString());
        assertEquals("Highest quality alpha blending methods", java.awt.RenderingHints.VALUE_ALPHA_INTERPOLATION_QUALITY.toString());
        assertEquals("Highest quality color rendering mode", java.awt.RenderingHints.VALUE_COLOR_RENDER_QUALITY.toString());
        assertEquals("Default color rendering mode", java.awt.RenderingHints.VALUE_COLOR_RENDER_DEFAULT.toString());
        assertEquals("Default stroke normalization", java.awt.RenderingHints.VALUE_STROKE_DEFAULT.toString());
        assertEquals("Pure stroke conversion for accurate paths", java.awt.RenderingHints.VALUE_STROKE_PURE.toString());
        assertEquals(false, java.awt.RenderingHints.KEY_RESOLUTION_VARIANT.isCompatibleValue("wrong-type"));
        assertEquals("Choose image resolutions based on a defaultheuristic", java.awt.RenderingHints.VALUE_RESOLUTION_VARIANT_DEFAULT.toString());
        assertEquals("Use only the standard resolution of an image", java.awt.RenderingHints.VALUE_RESOLUTION_VARIANT_BASE.toString());
        assertEquals("Choose image resolutions based on the DPIof the screen and transformin the Graphics2D context", java.awt.RenderingHints.VALUE_RESOLUTION_VARIANT_SIZE_FIT.toString());
        assertEquals("Choose image resolutions based only on the DPI of the screen", java.awt.RenderingHints.VALUE_RESOLUTION_VARIANT_DPI_FIT.toString());
    }

    @Test
    void checkTextAttribute() throws Exception {
        assertEquals(0.5f, java.awt.font.TextAttribute.WEIGHT_EXTRA_LIGHT);
        assertEquals(0.875f, java.awt.font.TextAttribute.WEIGHT_DEMILIGHT);
        assertEquals(1.0f, java.awt.font.TextAttribute.WEIGHT_REGULAR);
        assertEquals(1.5f, java.awt.font.TextAttribute.WEIGHT_MEDIUM);
        assertEquals(1.75f, java.awt.font.TextAttribute.WEIGHT_DEMIBOLD);
        assertEquals(2.25f, java.awt.font.TextAttribute.WEIGHT_HEAVY);
        assertEquals(2.5f, java.awt.font.TextAttribute.WEIGHT_EXTRABOLD);
        assertEquals(2.75f, java.awt.font.TextAttribute.WEIGHT_ULTRABOLD);
        assertEquals(0.875f, java.awt.font.TextAttribute.WIDTH_SEMI_CONDENSED);
        assertEquals(1.25f, java.awt.font.TextAttribute.WIDTH_SEMI_EXTENDED);
        assertEquals(1.5f, java.awt.font.TextAttribute.WIDTH_EXTENDED);
        assertEquals(0.0f, java.awt.font.TextAttribute.POSTURE_REGULAR);
        assertEquals(0.2f, java.awt.font.TextAttribute.POSTURE_OBLIQUE);
        assertEquals(1.0f, java.awt.font.TextAttribute.JUSTIFICATION_FULL);
        assertEquals(0.0f, java.awt.font.TextAttribute.JUSTIFICATION_NONE);
        assertEquals("java.awt.font.TextAttribute(input method highlight)", java.awt.font.TextAttribute.INPUT_METHOD_HIGHLIGHT.toString());
        assertEquals(1, java.awt.font.TextAttribute.UNDERLINE_LOW_ONE_PIXEL);
        assertEquals(4, java.awt.font.TextAttribute.UNDERLINE_LOW_GRAY);
        assertEquals(-0.04f, java.awt.font.TextAttribute.TRACKING_TIGHT);
        assertEquals(0.04f, java.awt.font.TextAttribute.TRACKING_LOOSE);
    }

    @Test
    void checkAccessibleAction() throws Exception {
        assertEquals("toggleexpand", javax.accessibility.AccessibleAction.TOGGLE_EXPAND);
        assertEquals("increment", javax.accessibility.AccessibleAction.INCREMENT);
        assertEquals("decrement", javax.accessibility.AccessibleAction.DECREMENT);
        assertEquals("click", javax.accessibility.AccessibleAction.CLICK);
        assertEquals("toggle popup", javax.accessibility.AccessibleAction.TOGGLE_POPUP);
    }

    @Test
    void checkAccessibleRelation() throws Exception {
        assertEquals("memberOf", javax.accessibility.AccessibleRelation.MEMBER_OF);
        assertEquals("controllerFor", javax.accessibility.AccessibleRelation.CONTROLLER_FOR);
        assertEquals("controlledBy", javax.accessibility.AccessibleRelation.CONTROLLED_BY);
    }

    @Test
    void checkAccessibleRole() throws Exception {
        assertEquals("alert", javax.accessibility.AccessibleRole.ALERT.toDisplayString(java.util.Locale.US));
        assertEquals("column header", javax.accessibility.AccessibleRole.COLUMN_HEADER.toDisplayString(java.util.Locale.US));
        assertEquals("desktop icon", javax.accessibility.AccessibleRole.DESKTOP_ICON.toDisplayString(java.util.Locale.US));
        assertEquals("HTML container", javax.accessibility.AccessibleRole.HTML_CONTAINER.toDisplayString(java.util.Locale.US));
        assertEquals("internal frame", javax.accessibility.AccessibleRole.INTERNAL_FRAME.toDisplayString(java.util.Locale.US));
        assertEquals("desktop pane", javax.accessibility.AccessibleRole.DESKTOP_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("option pane", javax.accessibility.AccessibleRole.OPTION_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("window", javax.accessibility.AccessibleRole.WINDOW.toDisplayString(java.util.Locale.US));
        assertEquals("color chooser", javax.accessibility.AccessibleRole.COLOR_CHOOSER.toDisplayString(java.util.Locale.US));
        assertEquals("directory pane", javax.accessibility.AccessibleRole.DIRECTORY_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("file chooser", javax.accessibility.AccessibleRole.FILE_CHOOSER.toDisplayString(java.util.Locale.US));
        assertEquals("filler", javax.accessibility.AccessibleRole.FILLER.toDisplayString(java.util.Locale.US));
        assertEquals("root pane", javax.accessibility.AccessibleRole.ROOT_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("glass pane", javax.accessibility.AccessibleRole.GLASS_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("layered pane", javax.accessibility.AccessibleRole.LAYERED_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("list", javax.accessibility.AccessibleRole.LIST.toDisplayString(java.util.Locale.US));
        assertEquals("page tab list", javax.accessibility.AccessibleRole.PAGE_TAB_LIST.toDisplayString(java.util.Locale.US));
        assertEquals("page tab", javax.accessibility.AccessibleRole.PAGE_TAB.toDisplayString(java.util.Locale.US));
        assertEquals("progress bar", javax.accessibility.AccessibleRole.PROGRESS_BAR.toDisplayString(java.util.Locale.US));
        assertEquals("password text", javax.accessibility.AccessibleRole.PASSWORD_TEXT.toDisplayString(java.util.Locale.US));
        assertEquals("toggle button", javax.accessibility.AccessibleRole.TOGGLE_BUTTON.toDisplayString(java.util.Locale.US));
        assertEquals("radio button", javax.accessibility.AccessibleRole.RADIO_BUTTON.toDisplayString(java.util.Locale.US));
        assertEquals("row header", javax.accessibility.AccessibleRole.ROW_HEADER.toDisplayString(java.util.Locale.US));
        assertEquals("scroll bar", javax.accessibility.AccessibleRole.SCROLL_BAR.toDisplayString(java.util.Locale.US));
        assertEquals("viewport", javax.accessibility.AccessibleRole.VIEWPORT.toDisplayString(java.util.Locale.US));
        assertEquals("slider", javax.accessibility.AccessibleRole.SLIDER.toDisplayString(java.util.Locale.US));
        assertEquals("split pane", javax.accessibility.AccessibleRole.SPLIT_PANE.toDisplayString(java.util.Locale.US));
        assertEquals("table", javax.accessibility.AccessibleRole.TABLE.toDisplayString(java.util.Locale.US));
        assertEquals("text", javax.accessibility.AccessibleRole.TEXT.toDisplayString(java.util.Locale.US));
        assertEquals("tree", javax.accessibility.AccessibleRole.TREE.toDisplayString(java.util.Locale.US));
    }

    @Test
    void checkAccessibleRole27() throws Exception {
        assertEquals("tool bar", javax.accessibility.AccessibleRole.TOOL_BAR.toDisplayString(java.util.Locale.US));
        assertEquals("tool tip", javax.accessibility.AccessibleRole.TOOL_TIP.toDisplayString(java.util.Locale.US));
        assertEquals("AWT component", javax.accessibility.AccessibleRole.AWT_COMPONENT.toDisplayString(java.util.Locale.US));
        assertEquals("swing component", javax.accessibility.AccessibleRole.SWING_COMPONENT.toDisplayString(java.util.Locale.US));
        assertEquals("unknown", javax.accessibility.AccessibleRole.UNKNOWN.toDisplayString(java.util.Locale.US));
        assertEquals("header", javax.accessibility.AccessibleRole.HEADER.toDisplayString(java.util.Locale.US));
        assertEquals("footer", javax.accessibility.AccessibleRole.FOOTER.toDisplayString(java.util.Locale.US));
        assertEquals("paragraph", javax.accessibility.AccessibleRole.PARAGRAPH.toDisplayString(java.util.Locale.US));
        assertEquals("ruler", javax.accessibility.AccessibleRole.RULER.toDisplayString(java.util.Locale.US));
        assertEquals("progress monitor", javax.accessibility.AccessibleRole.PROGRESS_MONITOR.toDisplayString(java.util.Locale.US));
    }

    @Test
    void checkAccessibleState() throws Exception {
        assertEquals("pressed", javax.accessibility.AccessibleState.PRESSED.toDisplayString(java.util.Locale.US));
        assertEquals("armed", javax.accessibility.AccessibleState.ARMED.toDisplayString(java.util.Locale.US));
        assertEquals("expandable", javax.accessibility.AccessibleState.EXPANDABLE.toDisplayString(java.util.Locale.US));
        assertEquals("collapsed", javax.accessibility.AccessibleState.COLLAPSED.toDisplayString(java.util.Locale.US));
        assertEquals("expanded", javax.accessibility.AccessibleState.EXPANDED.toDisplayString(java.util.Locale.US));
        assertEquals("focusable", javax.accessibility.AccessibleState.FOCUSABLE.toDisplayString(java.util.Locale.US));
        assertEquals("iconified", javax.accessibility.AccessibleState.ICONIFIED.toDisplayString(java.util.Locale.US));
        assertEquals("opaque", javax.accessibility.AccessibleState.OPAQUE.toDisplayString(java.util.Locale.US));
        assertEquals("selectable", javax.accessibility.AccessibleState.SELECTABLE.toDisplayString(java.util.Locale.US));
        assertEquals("transient", javax.accessibility.AccessibleState.TRANSIENT.toDisplayString(java.util.Locale.US));
        assertEquals("manages descendants", javax.accessibility.AccessibleState.MANAGES_DESCENDANTS.toDisplayString(java.util.Locale.US));
        assertEquals("indeterminate", javax.accessibility.AccessibleState.INDETERMINATE.toDisplayString(java.util.Locale.US));
        assertEquals("truncated", javax.accessibility.AccessibleState.TRUNCATED.toDisplayString(java.util.Locale.US));
    }

    @Test
    void checkARRAY() throws Exception {
        assertEquals("text/plain; charset=\"utf-8\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_HOST.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_HOST.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_UTF_16.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_UTF_16.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16be\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_UTF_16BE.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_UTF_16BE.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16le\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_UTF_16LE.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_UTF_16LE.getRepresentationClassName());
        assertEquals("text/plain; charset=\"us-ascii\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_US_ASCII.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_PLAIN_US_ASCII.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-8\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_HOST.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_HOST.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-8\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_8.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_8.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_16.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_16.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16be\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_16BE.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_16BE.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16le\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_16LE.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_UTF_16LE.getRepresentationClassName());
        assertEquals("text/html; charset=\"us-ascii\"", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_US_ASCII.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.TEXT_HTML_US_ASCII.getRepresentationClassName());
        assertEquals("application/postscript", javax.print.DocFlavor.BYTE_ARRAY.POSTSCRIPT.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.POSTSCRIPT.getRepresentationClassName());
        assertEquals("application/vnd.hp-pcl", javax.print.DocFlavor.BYTE_ARRAY.PCL.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.PCL.getRepresentationClassName());
        assertEquals("image/gif", javax.print.DocFlavor.BYTE_ARRAY.GIF.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.GIF.getRepresentationClassName());
        assertEquals("image/jpeg", javax.print.DocFlavor.BYTE_ARRAY.JPEG.getMimeType());
        assertEquals("[B", javax.print.DocFlavor.BYTE_ARRAY.JPEG.getRepresentationClassName());
    }

    @Test
    void checkSTREAM() throws Exception {
        assertEquals("text/plain; charset=\"utf-8\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_HOST.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_HOST.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-8\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_8.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_8.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_16.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_16.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16be\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_16BE.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_16BE.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16le\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_16LE.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_UTF_16LE.getRepresentationClassName());
        assertEquals("text/plain; charset=\"us-ascii\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_US_ASCII.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_PLAIN_US_ASCII.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-8\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_HOST.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_HOST.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-8\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_8.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_8.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_16.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_16.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16be\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_16BE.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_16BE.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16le\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_16LE.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_UTF_16LE.getRepresentationClassName());
        assertEquals("text/html; charset=\"us-ascii\"", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_US_ASCII.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.TEXT_HTML_US_ASCII.getRepresentationClassName());
        assertEquals("application/postscript", javax.print.DocFlavor.INPUT_STREAM.POSTSCRIPT.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.POSTSCRIPT.getRepresentationClassName());
        assertEquals("application/vnd.hp-pcl", javax.print.DocFlavor.INPUT_STREAM.PCL.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.PCL.getRepresentationClassName());
        assertEquals("image/gif", javax.print.DocFlavor.INPUT_STREAM.GIF.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.GIF.getRepresentationClassName());
    }

    @Test
    void checkSTREAM31() throws Exception {
        assertEquals("application/octet-stream", javax.print.DocFlavor.INPUT_STREAM.AUTOSENSE.getMimeType());
        assertEquals("java.io.InputStream", javax.print.DocFlavor.INPUT_STREAM.AUTOSENSE.getRepresentationClassName());
    }

    @Test
    void checkREADER() throws Exception {
        assertEquals("text/html; charset=\"utf-16\"", javax.print.DocFlavor.READER.TEXT_HTML.getMimeType());
        assertEquals("java.io.Reader", javax.print.DocFlavor.READER.TEXT_HTML.getRepresentationClassName());
    }

    @Test
    void checkFORMATTED() throws Exception {
        assertEquals("application/x-java-jvm-local-objectref", javax.print.DocFlavor.SERVICE_FORMATTED.RENDERABLE_IMAGE.getMimeType());
        assertEquals("java.awt.image.renderable.RenderableImage", javax.print.DocFlavor.SERVICE_FORMATTED.RENDERABLE_IMAGE.getRepresentationClassName());
        assertEquals("application/x-java-jvm-local-objectref", javax.print.DocFlavor.SERVICE_FORMATTED.PAGEABLE.getMimeType());
        assertEquals("java.awt.print.Pageable", javax.print.DocFlavor.SERVICE_FORMATTED.PAGEABLE.getRepresentationClassName());
    }

    @Test
    void checkURL() throws Exception {
        assertEquals("text/plain; charset=\"utf-8\"", javax.print.DocFlavor.URL.TEXT_PLAIN_HOST.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_PLAIN_HOST.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-8\"", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_8.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_8.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16\"", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_16.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_16.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16be\"", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_16BE.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_16BE.getRepresentationClassName());
        assertEquals("text/plain; charset=\"utf-16le\"", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_16LE.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_PLAIN_UTF_16LE.getRepresentationClassName());
        assertEquals("text/plain; charset=\"us-ascii\"", javax.print.DocFlavor.URL.TEXT_PLAIN_US_ASCII.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_PLAIN_US_ASCII.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-8\"", javax.print.DocFlavor.URL.TEXT_HTML_HOST.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_HTML_HOST.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-8\"", javax.print.DocFlavor.URL.TEXT_HTML_UTF_8.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_HTML_UTF_8.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16\"", javax.print.DocFlavor.URL.TEXT_HTML_UTF_16.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_HTML_UTF_16.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16be\"", javax.print.DocFlavor.URL.TEXT_HTML_UTF_16BE.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_HTML_UTF_16BE.getRepresentationClassName());
        assertEquals("text/html; charset=\"utf-16le\"", javax.print.DocFlavor.URL.TEXT_HTML_UTF_16LE.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_HTML_UTF_16LE.getRepresentationClassName());
        assertEquals("text/html; charset=\"us-ascii\"", javax.print.DocFlavor.URL.TEXT_HTML_US_ASCII.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.TEXT_HTML_US_ASCII.getRepresentationClassName());
        assertEquals("application/pdf", javax.print.DocFlavor.URL.PDF.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.PDF.getRepresentationClassName());
        assertEquals("application/postscript", javax.print.DocFlavor.URL.POSTSCRIPT.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.POSTSCRIPT.getRepresentationClassName());
        assertEquals("application/vnd.hp-pcl", javax.print.DocFlavor.URL.PCL.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.PCL.getRepresentationClassName());
    }

    @Test
    void checkURL35() throws Exception {
        assertEquals("image/jpeg", javax.print.DocFlavor.URL.JPEG.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.JPEG.getRepresentationClassName());
        assertEquals("image/png", javax.print.DocFlavor.URL.PNG.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.PNG.getRepresentationClassName());
        assertEquals("application/octet-stream", javax.print.DocFlavor.URL.AUTOSENSE.getMimeType());
        assertEquals("java.net.URL", javax.print.DocFlavor.URL.AUTOSENSE.getRepresentationClassName());
    }

    @Test
    void checkEngineering() throws Exception {
        assertEquals(215.9f, javax.print.attribute.standard.MediaSize.Engineering.A.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(279.4f, javax.print.attribute.standard.MediaSize.Engineering.A.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(279.4f, javax.print.attribute.standard.MediaSize.Engineering.B.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(431.8f, javax.print.attribute.standard.MediaSize.Engineering.B.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(431.8f, javax.print.attribute.standard.MediaSize.Engineering.C.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(558.8f, javax.print.attribute.standard.MediaSize.Engineering.C.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(558.8f, javax.print.attribute.standard.MediaSize.Engineering.D.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(863.6f, javax.print.attribute.standard.MediaSize.Engineering.D.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(863.6f, javax.print.attribute.standard.MediaSize.Engineering.E.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1117.6f, javax.print.attribute.standard.MediaSize.Engineering.E.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkISO() throws Exception {
        assertEquals(841.0f, javax.print.attribute.standard.MediaSize.ISO.A0.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1189.0f, javax.print.attribute.standard.MediaSize.ISO.A0.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(594.0f, javax.print.attribute.standard.MediaSize.ISO.A1.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(841.0f, javax.print.attribute.standard.MediaSize.ISO.A1.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(420.0f, javax.print.attribute.standard.MediaSize.ISO.A2.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(594.0f, javax.print.attribute.standard.MediaSize.ISO.A2.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(297.0f, javax.print.attribute.standard.MediaSize.ISO.A3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(420.0f, javax.print.attribute.standard.MediaSize.ISO.A3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(148.0f, javax.print.attribute.standard.MediaSize.ISO.A5.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(210.0f, javax.print.attribute.standard.MediaSize.ISO.A5.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(105.0f, javax.print.attribute.standard.MediaSize.ISO.A6.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(148.0f, javax.print.attribute.standard.MediaSize.ISO.A6.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(74.0f, javax.print.attribute.standard.MediaSize.ISO.A7.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(105.0f, javax.print.attribute.standard.MediaSize.ISO.A7.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(52.0f, javax.print.attribute.standard.MediaSize.ISO.A8.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(74.0f, javax.print.attribute.standard.MediaSize.ISO.A8.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(37.0f, javax.print.attribute.standard.MediaSize.ISO.A9.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(52.0f, javax.print.attribute.standard.MediaSize.ISO.A9.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(26.0f, javax.print.attribute.standard.MediaSize.ISO.A10.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(37.0f, javax.print.attribute.standard.MediaSize.ISO.A10.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1000.0f, javax.print.attribute.standard.MediaSize.ISO.B0.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1414.0f, javax.print.attribute.standard.MediaSize.ISO.B0.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(707.0f, javax.print.attribute.standard.MediaSize.ISO.B1.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1000.0f, javax.print.attribute.standard.MediaSize.ISO.B1.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(500.0f, javax.print.attribute.standard.MediaSize.ISO.B2.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(707.0f, javax.print.attribute.standard.MediaSize.ISO.B2.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(353.0f, javax.print.attribute.standard.MediaSize.ISO.B3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(500.0f, javax.print.attribute.standard.MediaSize.ISO.B3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(250.0f, javax.print.attribute.standard.MediaSize.ISO.B4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(353.0f, javax.print.attribute.standard.MediaSize.ISO.B4.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkISO38() throws Exception {
        assertEquals(176.0f, javax.print.attribute.standard.MediaSize.ISO.B5.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(250.0f, javax.print.attribute.standard.MediaSize.ISO.B5.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(125.0f, javax.print.attribute.standard.MediaSize.ISO.B6.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(176.0f, javax.print.attribute.standard.MediaSize.ISO.B6.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(88.0f, javax.print.attribute.standard.MediaSize.ISO.B7.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(125.0f, javax.print.attribute.standard.MediaSize.ISO.B7.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(62.0f, javax.print.attribute.standard.MediaSize.ISO.B8.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(88.0f, javax.print.attribute.standard.MediaSize.ISO.B8.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(44.0f, javax.print.attribute.standard.MediaSize.ISO.B9.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(62.0f, javax.print.attribute.standard.MediaSize.ISO.B9.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(31.0f, javax.print.attribute.standard.MediaSize.ISO.B10.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(44.0f, javax.print.attribute.standard.MediaSize.ISO.B10.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(324.0f, javax.print.attribute.standard.MediaSize.ISO.C3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(458.0f, javax.print.attribute.standard.MediaSize.ISO.C3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(229.0f, javax.print.attribute.standard.MediaSize.ISO.C4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(324.0f, javax.print.attribute.standard.MediaSize.ISO.C4.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(162.0f, javax.print.attribute.standard.MediaSize.ISO.C5.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(229.0f, javax.print.attribute.standard.MediaSize.ISO.C5.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(114.0f, javax.print.attribute.standard.MediaSize.ISO.C6.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(162.0f, javax.print.attribute.standard.MediaSize.ISO.C6.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(110.0f, javax.print.attribute.standard.MediaSize.ISO.DESIGNATED_LONG.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(220.0f, javax.print.attribute.standard.MediaSize.ISO.DESIGNATED_LONG.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkJIS() throws Exception {
        assertEquals(1030.0f, javax.print.attribute.standard.MediaSize.JIS.B0.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1456.0f, javax.print.attribute.standard.MediaSize.JIS.B0.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(728.0f, javax.print.attribute.standard.MediaSize.JIS.B1.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(1030.0f, javax.print.attribute.standard.MediaSize.JIS.B1.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(515.0f, javax.print.attribute.standard.MediaSize.JIS.B2.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(728.0f, javax.print.attribute.standard.MediaSize.JIS.B2.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(364.0f, javax.print.attribute.standard.MediaSize.JIS.B3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(515.0f, javax.print.attribute.standard.MediaSize.JIS.B3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(257.0f, javax.print.attribute.standard.MediaSize.JIS.B4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(364.0f, javax.print.attribute.standard.MediaSize.JIS.B4.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(182.0f, javax.print.attribute.standard.MediaSize.JIS.B5.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(257.0f, javax.print.attribute.standard.MediaSize.JIS.B5.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(128.0f, javax.print.attribute.standard.MediaSize.JIS.B6.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(182.0f, javax.print.attribute.standard.MediaSize.JIS.B6.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(91.0f, javax.print.attribute.standard.MediaSize.JIS.B7.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(128.0f, javax.print.attribute.standard.MediaSize.JIS.B7.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(64.0f, javax.print.attribute.standard.MediaSize.JIS.B8.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(91.0f, javax.print.attribute.standard.MediaSize.JIS.B8.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(45.0f, javax.print.attribute.standard.MediaSize.JIS.B9.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(64.0f, javax.print.attribute.standard.MediaSize.JIS.B9.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(32.0f, javax.print.attribute.standard.MediaSize.JIS.B10.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(45.0f, javax.print.attribute.standard.MediaSize.JIS.B10.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(142.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_1.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(332.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_1.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(119.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_2.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(277.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_2.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(120.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(235.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(90.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(205.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_4.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkJIS40() throws Exception {
        assertEquals(92.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_30.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(235.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_30.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(90.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_40.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(225.0f, javax.print.attribute.standard.MediaSize.JIS.CHOU_40.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(287.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_0.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(382.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_0.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(270.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_1.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(382.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_1.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(240.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_2.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(332.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_2.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(216.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(277.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(197.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(267.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_4.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(190.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_5.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(240.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_5.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(162.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_6.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(229.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_6.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(142.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_7.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(205.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_7.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(119.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_8.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(197.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_8.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(229.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_20.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(324.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_20.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(228.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_A4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(312.0f, javax.print.attribute.standard.MediaSize.JIS.KAKU_A4.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(120.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_1.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(176.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_1.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(114.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_2.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(162.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_2.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkJIS41() throws Exception {
        assertEquals(98.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_3.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(148.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_3.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(105.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_4.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(235.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_4.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(95.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_5.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(217.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_5.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(98.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_6.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(190.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_6.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(92.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_7.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(165.0f, javax.print.attribute.standard.MediaSize.JIS.YOU_7.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkNA() throws Exception {
        assertEquals(215.9f, javax.print.attribute.standard.MediaSize.NA.LEGAL.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(355.6f, javax.print.attribute.standard.MediaSize.NA.LEGAL.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(127.0f, javax.print.attribute.standard.MediaSize.NA.NA_5X7.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(177.8f, javax.print.attribute.standard.MediaSize.NA.NA_5X7.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(203.2f, javax.print.attribute.standard.MediaSize.NA.NA_8X10.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(254.0f, javax.print.attribute.standard.MediaSize.NA.NA_8X10.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(98.425f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_9_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(225.425f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_9_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(104.775f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_10_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(241.3f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_10_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(114.3f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_11_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(263.525f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_11_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(120.65f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_12_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(279.4f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_12_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(127.0f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_14_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(292.1f, javax.print.attribute.standard.MediaSize.NA.NA_NUMBER_14_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(152.4f, javax.print.attribute.standard.MediaSize.NA.NA_6X9_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(228.6f, javax.print.attribute.standard.MediaSize.NA.NA_6X9_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(177.8f, javax.print.attribute.standard.MediaSize.NA.NA_7X9_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(228.6f, javax.print.attribute.standard.MediaSize.NA.NA_7X9_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(228.6f, javax.print.attribute.standard.MediaSize.NA.NA_9x11_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(279.4f, javax.print.attribute.standard.MediaSize.NA.NA_9x11_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(228.6f, javax.print.attribute.standard.MediaSize.NA.NA_9x12_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(304.8f, javax.print.attribute.standard.MediaSize.NA.NA_9x12_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(254.0f, javax.print.attribute.standard.MediaSize.NA.NA_10x13_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(330.2f, javax.print.attribute.standard.MediaSize.NA.NA_10x13_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(254.0f, javax.print.attribute.standard.MediaSize.NA.NA_10x14_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(355.6f, javax.print.attribute.standard.MediaSize.NA.NA_10x14_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(254.0f, javax.print.attribute.standard.MediaSize.NA.NA_10X15_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(381.0f, javax.print.attribute.standard.MediaSize.NA.NA_10X15_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void checkOther() throws Exception {
        assertEquals(184.15f, javax.print.attribute.standard.MediaSize.Other.EXECUTIVE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(266.7f, javax.print.attribute.standard.MediaSize.Other.EXECUTIVE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(279.4f, javax.print.attribute.standard.MediaSize.Other.LEDGER.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(431.8f, javax.print.attribute.standard.MediaSize.Other.LEDGER.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(279.4f, javax.print.attribute.standard.MediaSize.Other.TABLOID.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(431.8f, javax.print.attribute.standard.MediaSize.Other.TABLOID.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(139.7f, javax.print.attribute.standard.MediaSize.Other.INVOICE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(215.9f, javax.print.attribute.standard.MediaSize.Other.INVOICE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(215.9f, javax.print.attribute.standard.MediaSize.Other.FOLIO.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(330.2f, javax.print.attribute.standard.MediaSize.Other.FOLIO.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(215.9f, javax.print.attribute.standard.MediaSize.Other.QUARTO.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(275.082f, javax.print.attribute.standard.MediaSize.Other.QUARTO.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(110.0f, javax.print.attribute.standard.MediaSize.Other.ITALY_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(230.0f, javax.print.attribute.standard.MediaSize.Other.ITALY_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(98.298f, javax.print.attribute.standard.MediaSize.Other.MONARCH_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(190.5f, javax.print.attribute.standard.MediaSize.Other.MONARCH_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(92.075f, javax.print.attribute.standard.MediaSize.Other.PERSONAL_ENVELOPE.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(165.1f, javax.print.attribute.standard.MediaSize.Other.PERSONAL_ENVELOPE.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(100.0f, javax.print.attribute.standard.MediaSize.Other.JAPANESE_POSTCARD.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(148.0f, javax.print.attribute.standard.MediaSize.Other.JAPANESE_POSTCARD.getY(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(148.0f, javax.print.attribute.standard.MediaSize.Other.JAPANESE_DOUBLE_POSTCARD.getX(javax.print.attribute.Size2DSyntax.MM));
        assertEquals(200.0f, javax.print.attribute.standard.MediaSize.Other.JAPANESE_DOUBLE_POSTCARD.getY(javax.print.attribute.Size2DSyntax.MM));
    }

    @Test
    void javax_sound_sampled_AudioFileFormat_Type() throws Exception {
        assertEquals("AIFF-C", javax.sound.sampled.AudioFileFormat.Type.AIFC.toString());
        assertEquals("SND", javax.sound.sampled.AudioFileFormat.Type.SND.toString());
    }

    @Test
    void javax_sound_sampled_BooleanControl_Type() throws Exception {
        assertEquals("Apply Reverb", javax.sound.sampled.BooleanControl.Type.APPLY_REVERB.toString());
    }

    @Test
    void javax_sound_sampled_FloatControl_Type() throws Exception {
        assertEquals("AUX Send", javax.sound.sampled.FloatControl.Type.AUX_SEND.toString());
        assertEquals("AUX Return", javax.sound.sampled.FloatControl.Type.AUX_RETURN.toString());
        assertEquals("Reverb Send", javax.sound.sampled.FloatControl.Type.REVERB_SEND.toString());
        assertEquals("Reverb Return", javax.sound.sampled.FloatControl.Type.REVERB_RETURN.toString());
        assertEquals("Volume", javax.sound.sampled.FloatControl.Type.VOLUME.toString());
        assertEquals("Pan", javax.sound.sampled.FloatControl.Type.PAN.toString());
        assertEquals("Balance", javax.sound.sampled.FloatControl.Type.BALANCE.toString());
        assertEquals("Sample Rate", javax.sound.sampled.FloatControl.Type.SAMPLE_RATE.toString());
    }

    @Test
    void javax_sound_sampled_LineEvent_Type() throws Exception {
        assertEquals("Open", javax.sound.sampled.LineEvent.Type.OPEN.toString());
        assertEquals("Close", javax.sound.sampled.LineEvent.Type.CLOSE.toString());
        assertEquals("Start", javax.sound.sampled.LineEvent.Type.START.toString());
        assertEquals("Stop", javax.sound.sampled.LineEvent.Type.STOP.toString());
    }

    @Test
    void checkInfo() throws Exception {
        assertEquals("MICROPHONE source port", javax.sound.sampled.Port.Info.MICROPHONE.toString());
        assertEquals("LINE_IN source port", javax.sound.sampled.Port.Info.LINE_IN.toString());
        assertEquals("COMPACT_DISC source port", javax.sound.sampled.Port.Info.COMPACT_DISC.toString());
        assertEquals("SPEAKER target port", javax.sound.sampled.Port.Info.SPEAKER.toString());
        assertEquals("HEADPHONE target port", javax.sound.sampled.Port.Info.HEADPHONE.toString());
        assertEquals("LINE_OUT target port", javax.sound.sampled.Port.Info.LINE_OUT.toString());
    }

    @Test
    void checkDatatypeConstants() throws Exception {
        assertEquals("{http://www.w3.org/2001/XMLSchema}time", javax.xml.datatype.DatatypeConstants.TIME.toString());
        assertEquals("{http://www.w3.org/2001/XMLSchema}date", javax.xml.datatype.DatatypeConstants.DATE.toString());
        assertEquals("{http://www.w3.org/2001/XMLSchema}gYearMonth", javax.xml.datatype.DatatypeConstants.GYEARMONTH.toString());
        assertEquals("{http://www.w3.org/2001/XMLSchema}gMonthDay", javax.xml.datatype.DatatypeConstants.GMONTHDAY.toString());
        assertEquals("{http://www.w3.org/2001/XMLSchema}gYear", javax.xml.datatype.DatatypeConstants.GYEAR.toString());
        assertEquals("{http://www.w3.org/2001/XMLSchema}gMonth", javax.xml.datatype.DatatypeConstants.GMONTH.toString());
        assertEquals("{http://www.w3.org/2001/XMLSchema}gDay", javax.xml.datatype.DatatypeConstants.GDAY.toString());
    }

    @Test
    void checkDatatypeFactory() throws Exception {
        assertEquals("com.sun.org.apache.xerces.internal.jaxp.datatype.DatatypeFactoryImpl", javax.xml.datatype.DatatypeFactory.DATATYPEFACTORY_IMPLEMENTATION_CLASS);
    }

    @Test
    void checkXPathConstants() throws Exception {
        assertEquals("{http://www.w3.org/1999/XSL/Transform}STRING", javax.xml.xpath.XPathConstants.STRING.toString());
    }

    @Test
    void checkPurpose() throws Exception {
        assertEquals("sign", javax.xml.crypto.KeySelector.Purpose.SIGN.toString());
        assertEquals("verify", javax.xml.crypto.KeySelector.Purpose.VERIFY.toString());
        assertEquals("encrypt", javax.xml.crypto.KeySelector.Purpose.ENCRYPT.toString());
        assertEquals("decrypt", javax.xml.crypto.KeySelector.Purpose.DECRYPT.toString());
    }

    @Test
    void checkLiteral() throws Exception {
        assertEquals("jakarta.enterprise.context.ApplicationScoped", jakarta.enterprise.context.ApplicationScoped.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral54() throws Exception {
        assertEquals("jakarta.enterprise.context.BeforeDestroyed", jakarta.enterprise.context.BeforeDestroyed.Literal.REQUEST.annotationType().getName());
        assertEquals("jakarta.enterprise.context.BeforeDestroyed", jakarta.enterprise.context.BeforeDestroyed.Literal.CONVERSATION.annotationType().getName());
        assertEquals("jakarta.enterprise.context.BeforeDestroyed", jakarta.enterprise.context.BeforeDestroyed.Literal.APPLICATION.annotationType().getName());
    }

    @Test
    void checkLiteral55() throws Exception {
        assertEquals("jakarta.enterprise.context.ConversationScoped", jakarta.enterprise.context.ConversationScoped.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral56() throws Exception {
        assertEquals("jakarta.enterprise.context.Dependent", jakarta.enterprise.context.Dependent.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral57() throws Exception {
        assertEquals("jakarta.enterprise.context.Destroyed", jakarta.enterprise.context.Destroyed.Literal.REQUEST.annotationType().getName());
        assertEquals("jakarta.enterprise.context.Destroyed", jakarta.enterprise.context.Destroyed.Literal.SESSION.annotationType().getName());
        assertEquals("jakarta.enterprise.context.Destroyed", jakarta.enterprise.context.Destroyed.Literal.APPLICATION.annotationType().getName());
    }

    @Test
    void checkLiteral58() throws Exception {
        assertEquals("jakarta.enterprise.context.Initialized", jakarta.enterprise.context.Initialized.Literal.REQUEST.annotationType().getName());
        assertEquals("jakarta.enterprise.context.Initialized", jakarta.enterprise.context.Initialized.Literal.CONVERSATION.annotationType().getName());
        assertEquals("jakarta.enterprise.context.Initialized", jakarta.enterprise.context.Initialized.Literal.SESSION.annotationType().getName());
    }

    @Test
    void checkLiteral59() throws Exception {
        assertEquals("jakarta.enterprise.context.RequestScoped", jakarta.enterprise.context.RequestScoped.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral60() throws Exception {
        assertEquals("jakarta.enterprise.context.SessionScoped", jakarta.enterprise.context.SessionScoped.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral61() throws Exception {
        assertEquals("jakarta.enterprise.inject.Alternative", jakarta.enterprise.inject.Alternative.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral62() throws Exception {
        assertEquals("jakarta.enterprise.inject.Specializes", jakarta.enterprise.inject.Specializes.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral63() throws Exception {
        assertEquals("jakarta.enterprise.inject.TransientReference", jakarta.enterprise.inject.TransientReference.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkLiteral64() throws Exception {
        assertEquals("jakarta.enterprise.inject.Vetoed", jakarta.enterprise.inject.Vetoed.Literal.INSTANCE.annotationType().getName());
    }

    @Test
    void checkQualifierLiteral() throws Exception {
        assertEquals("jakarta.inject.Qualifier", jakarta.enterprise.inject.literal.QualifierLiteral.INSTANCE.annotationType().getName());
    }

    @Test
    void checkSingletonLiteral() throws Exception {
        assertEquals("jakarta.inject.Singleton", jakarta.enterprise.inject.literal.SingletonLiteral.INSTANCE.annotationType().getName());
    }

    @Test
    void checkMediaType67() throws Exception {
        assertEquals("*", jakarta.ws.rs.core.MediaType.WILDCARD_TYPE.getType());
        assertEquals("*", jakarta.ws.rs.core.MediaType.WILDCARD_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_ATOM_XML_TYPE.getType());
        assertEquals("atom+xml", jakarta.ws.rs.core.MediaType.APPLICATION_ATOM_XML_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_XHTML_XML_TYPE.getType());
        assertEquals("xhtml+xml", jakarta.ws.rs.core.MediaType.APPLICATION_XHTML_XML_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_SVG_XML_TYPE.getType());
        assertEquals("svg+xml", jakarta.ws.rs.core.MediaType.APPLICATION_SVG_XML_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_FORM_URLENCODED_TYPE.getType());
        assertEquals("x-www-form-urlencoded", jakarta.ws.rs.core.MediaType.APPLICATION_FORM_URLENCODED_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_OCTET_STREAM_TYPE.getType());
        assertEquals("octet-stream", jakarta.ws.rs.core.MediaType.APPLICATION_OCTET_STREAM_TYPE.getSubtype());
        assertEquals("text", jakarta.ws.rs.core.MediaType.TEXT_XML_TYPE.getType());
        assertEquals("xml", jakarta.ws.rs.core.MediaType.TEXT_XML_TYPE.getSubtype());
        assertEquals("text", jakarta.ws.rs.core.MediaType.TEXT_HTML_TYPE.getType());
        assertEquals("html", jakarta.ws.rs.core.MediaType.TEXT_HTML_TYPE.getSubtype());
        assertEquals("text", jakarta.ws.rs.core.MediaType.SERVER_SENT_EVENTS_TYPE.getType());
        assertEquals("event-stream", jakarta.ws.rs.core.MediaType.SERVER_SENT_EVENTS_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_JSON_PATCH_JSON_TYPE.getType());
        assertEquals("json-patch+json", jakarta.ws.rs.core.MediaType.APPLICATION_JSON_PATCH_JSON_TYPE.getSubtype());
        assertEquals("application", jakarta.ws.rs.core.MediaType.APPLICATION_MERGE_PATCH_JSON_TYPE.getType());
        assertEquals("merge-patch+json", jakarta.ws.rs.core.MediaType.APPLICATION_MERGE_PATCH_JSON_TYPE.getSubtype());
    }
}
