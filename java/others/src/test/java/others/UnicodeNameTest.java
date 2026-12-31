// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;
import java.lang.Character.UnicodeBlock;
import java.lang.Character.UnicodeScript;

import static org.junit.jupiter.api.Assertions.*;

class UnicodeNameTest {
    @Test
    void unicodeBlockFromLATIN_1_SUPPLEMENT() {
        assertSame(UnicodeBlock.LATIN_1_SUPPLEMENT, UnicodeBlock.forName("LATIN_1_SUPPLEMENT"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_A, UnicodeBlock.forName("LATIN_EXTENDED_A"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_B, UnicodeBlock.forName("LATIN_EXTENDED_B"));
        assertSame(UnicodeBlock.IPA_EXTENSIONS, UnicodeBlock.forName("IPA_EXTENSIONS"));
        assertSame(UnicodeBlock.SPACING_MODIFIER_LETTERS, UnicodeBlock.forName("SPACING_MODIFIER_LETTERS"));
        assertSame(UnicodeBlock.COMBINING_DIACRITICAL_MARKS, UnicodeBlock.forName("COMBINING_DIACRITICAL_MARKS"));
        assertSame(UnicodeBlock.GREEK, UnicodeBlock.forName("GREEK"));
        assertSame(UnicodeBlock.CYRILLIC, UnicodeBlock.forName("CYRILLIC"));
        assertSame(UnicodeBlock.ARMENIAN, UnicodeBlock.forName("ARMENIAN"));
        assertSame(UnicodeBlock.HEBREW, UnicodeBlock.forName("HEBREW"));
        assertSame(UnicodeBlock.ARABIC, UnicodeBlock.forName("ARABIC"));
        assertSame(UnicodeBlock.DEVANAGARI, UnicodeBlock.forName("DEVANAGARI"));
        assertSame(UnicodeBlock.BENGALI, UnicodeBlock.forName("BENGALI"));
        assertSame(UnicodeBlock.GURMUKHI, UnicodeBlock.forName("GURMUKHI"));
        assertSame(UnicodeBlock.GUJARATI, UnicodeBlock.forName("GUJARATI"));
        assertSame(UnicodeBlock.ORIYA, UnicodeBlock.forName("ORIYA"));
        assertSame(UnicodeBlock.TAMIL, UnicodeBlock.forName("TAMIL"));
        assertSame(UnicodeBlock.TELUGU, UnicodeBlock.forName("TELUGU"));
        assertSame(UnicodeBlock.KANNADA, UnicodeBlock.forName("KANNADA"));
        assertSame(UnicodeBlock.MALAYALAM, UnicodeBlock.forName("MALAYALAM"));
    }

    @Test
    void unicodeBlockFromTHAI() {
        assertSame(UnicodeBlock.THAI, UnicodeBlock.forName("THAI"));
        assertSame(UnicodeBlock.LAO, UnicodeBlock.forName("LAO"));
        assertSame(UnicodeBlock.TIBETAN, UnicodeBlock.forName("TIBETAN"));
        assertSame(UnicodeBlock.GEORGIAN, UnicodeBlock.forName("GEORGIAN"));
        assertSame(UnicodeBlock.HANGUL_JAMO, UnicodeBlock.forName("HANGUL_JAMO"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_ADDITIONAL, UnicodeBlock.forName("LATIN_EXTENDED_ADDITIONAL"));
        assertSame(UnicodeBlock.GREEK_EXTENDED, UnicodeBlock.forName("GREEK_EXTENDED"));
        assertSame(UnicodeBlock.GENERAL_PUNCTUATION, UnicodeBlock.forName("GENERAL_PUNCTUATION"));
        assertSame(UnicodeBlock.SUPERSCRIPTS_AND_SUBSCRIPTS, UnicodeBlock.forName("SUPERSCRIPTS_AND_SUBSCRIPTS"));
        assertSame(UnicodeBlock.CURRENCY_SYMBOLS, UnicodeBlock.forName("CURRENCY_SYMBOLS"));
        assertSame(UnicodeBlock.COMBINING_MARKS_FOR_SYMBOLS, UnicodeBlock.forName("COMBINING_MARKS_FOR_SYMBOLS"));
        assertSame(UnicodeBlock.LETTERLIKE_SYMBOLS, UnicodeBlock.forName("LETTERLIKE_SYMBOLS"));
        assertSame(UnicodeBlock.NUMBER_FORMS, UnicodeBlock.forName("NUMBER_FORMS"));
        assertSame(UnicodeBlock.ARROWS, UnicodeBlock.forName("ARROWS"));
        assertSame(UnicodeBlock.MATHEMATICAL_OPERATORS, UnicodeBlock.forName("MATHEMATICAL_OPERATORS"));
        assertSame(UnicodeBlock.MISCELLANEOUS_TECHNICAL, UnicodeBlock.forName("MISCELLANEOUS_TECHNICAL"));
        assertSame(UnicodeBlock.CONTROL_PICTURES, UnicodeBlock.forName("CONTROL_PICTURES"));
        assertSame(UnicodeBlock.OPTICAL_CHARACTER_RECOGNITION, UnicodeBlock.forName("OPTICAL_CHARACTER_RECOGNITION"));
        assertSame(UnicodeBlock.ENCLOSED_ALPHANUMERICS, UnicodeBlock.forName("ENCLOSED_ALPHANUMERICS"));
        assertSame(UnicodeBlock.BOX_DRAWING, UnicodeBlock.forName("BOX_DRAWING"));
    }

    @Test
    void unicodeBlockFromBLOCK_ELEMENTS() {
        assertSame(UnicodeBlock.BLOCK_ELEMENTS, UnicodeBlock.forName("BLOCK_ELEMENTS"));
        assertSame(UnicodeBlock.GEOMETRIC_SHAPES, UnicodeBlock.forName("GEOMETRIC_SHAPES"));
        assertSame(UnicodeBlock.MISCELLANEOUS_SYMBOLS, UnicodeBlock.forName("MISCELLANEOUS_SYMBOLS"));
        assertSame(UnicodeBlock.DINGBATS, UnicodeBlock.forName("DINGBATS"));
        assertSame(UnicodeBlock.CJK_SYMBOLS_AND_PUNCTUATION, UnicodeBlock.forName("CJK_SYMBOLS_AND_PUNCTUATION"));
        assertSame(UnicodeBlock.HIRAGANA, UnicodeBlock.forName("HIRAGANA"));
        assertSame(UnicodeBlock.KATAKANA, UnicodeBlock.forName("KATAKANA"));
        assertSame(UnicodeBlock.BOPOMOFO, UnicodeBlock.forName("BOPOMOFO"));
        assertSame(UnicodeBlock.HANGUL_COMPATIBILITY_JAMO, UnicodeBlock.forName("HANGUL_COMPATIBILITY_JAMO"));
        assertSame(UnicodeBlock.KANBUN, UnicodeBlock.forName("KANBUN"));
        assertSame(UnicodeBlock.ENCLOSED_CJK_LETTERS_AND_MONTHS, UnicodeBlock.forName("ENCLOSED_CJK_LETTERS_AND_MONTHS"));
        assertSame(UnicodeBlock.CJK_COMPATIBILITY, UnicodeBlock.forName("CJK_COMPATIBILITY"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS"));
        assertSame(UnicodeBlock.HANGUL_SYLLABLES, UnicodeBlock.forName("HANGUL_SYLLABLES"));
        assertSame(UnicodeBlock.PRIVATE_USE_AREA, UnicodeBlock.forName("PRIVATE_USE_AREA"));
        assertSame(UnicodeBlock.CJK_COMPATIBILITY_IDEOGRAPHS, UnicodeBlock.forName("CJK_COMPATIBILITY_IDEOGRAPHS"));
        assertSame(UnicodeBlock.ALPHABETIC_PRESENTATION_FORMS, UnicodeBlock.forName("ALPHABETIC_PRESENTATION_FORMS"));
        assertSame(UnicodeBlock.ARABIC_PRESENTATION_FORMS_A, UnicodeBlock.forName("ARABIC_PRESENTATION_FORMS_A"));
        assertSame(UnicodeBlock.COMBINING_HALF_MARKS, UnicodeBlock.forName("COMBINING_HALF_MARKS"));
        assertSame(UnicodeBlock.CJK_COMPATIBILITY_FORMS, UnicodeBlock.forName("CJK_COMPATIBILITY_FORMS"));
    }

    @Test
    void unicodeBlockFromSMALL_FORM_VARIANTS() {
        assertSame(UnicodeBlock.SMALL_FORM_VARIANTS, UnicodeBlock.forName("SMALL_FORM_VARIANTS"));
        assertSame(UnicodeBlock.ARABIC_PRESENTATION_FORMS_B, UnicodeBlock.forName("ARABIC_PRESENTATION_FORMS_B"));
        assertSame(UnicodeBlock.HALFWIDTH_AND_FULLWIDTH_FORMS, UnicodeBlock.forName("HALFWIDTH_AND_FULLWIDTH_FORMS"));
        assertSame(UnicodeBlock.SPECIALS, UnicodeBlock.forName("SPECIALS"));
        assertSame(UnicodeBlock.SYRIAC, UnicodeBlock.forName("SYRIAC"));
        assertSame(UnicodeBlock.THAANA, UnicodeBlock.forName("THAANA"));
        assertSame(UnicodeBlock.SINHALA, UnicodeBlock.forName("SINHALA"));
        assertSame(UnicodeBlock.MYANMAR, UnicodeBlock.forName("MYANMAR"));
        assertSame(UnicodeBlock.ETHIOPIC, UnicodeBlock.forName("ETHIOPIC"));
        assertSame(UnicodeBlock.CHEROKEE, UnicodeBlock.forName("CHEROKEE"));
        assertSame(UnicodeBlock.UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS, UnicodeBlock.forName("UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS"));
        assertSame(UnicodeBlock.OGHAM, UnicodeBlock.forName("OGHAM"));
        assertSame(UnicodeBlock.RUNIC, UnicodeBlock.forName("RUNIC"));
        assertSame(UnicodeBlock.KHMER, UnicodeBlock.forName("KHMER"));
        assertSame(UnicodeBlock.MONGOLIAN, UnicodeBlock.forName("MONGOLIAN"));
        assertSame(UnicodeBlock.BRAILLE_PATTERNS, UnicodeBlock.forName("BRAILLE_PATTERNS"));
        assertSame(UnicodeBlock.CJK_RADICALS_SUPPLEMENT, UnicodeBlock.forName("CJK_RADICALS_SUPPLEMENT"));
        assertSame(UnicodeBlock.KANGXI_RADICALS, UnicodeBlock.forName("KANGXI_RADICALS"));
        assertSame(UnicodeBlock.IDEOGRAPHIC_DESCRIPTION_CHARACTERS, UnicodeBlock.forName("IDEOGRAPHIC_DESCRIPTION_CHARACTERS"));
        assertSame(UnicodeBlock.BOPOMOFO_EXTENDED, UnicodeBlock.forName("BOPOMOFO_EXTENDED"));
    }

    @Test
    void unicodeBlockFromCJK_UNIFIED_IDEOGRAPHS_EXTENSION_A() {
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_A, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_A"));
        assertSame(UnicodeBlock.YI_SYLLABLES, UnicodeBlock.forName("YI_SYLLABLES"));
        assertSame(UnicodeBlock.YI_RADICALS, UnicodeBlock.forName("YI_RADICALS"));
        assertSame(UnicodeBlock.CYRILLIC_SUPPLEMENTARY, UnicodeBlock.forName("CYRILLIC_SUPPLEMENTARY"));
        assertSame(UnicodeBlock.TAGALOG, UnicodeBlock.forName("TAGALOG"));
        assertSame(UnicodeBlock.HANUNOO, UnicodeBlock.forName("HANUNOO"));
        assertSame(UnicodeBlock.BUHID, UnicodeBlock.forName("BUHID"));
        assertSame(UnicodeBlock.TAGBANWA, UnicodeBlock.forName("TAGBANWA"));
        assertSame(UnicodeBlock.LIMBU, UnicodeBlock.forName("LIMBU"));
        assertSame(UnicodeBlock.TAI_LE, UnicodeBlock.forName("TAI_LE"));
        assertSame(UnicodeBlock.KHMER_SYMBOLS, UnicodeBlock.forName("KHMER_SYMBOLS"));
        assertSame(UnicodeBlock.PHONETIC_EXTENSIONS, UnicodeBlock.forName("PHONETIC_EXTENSIONS"));
        assertSame(UnicodeBlock.MISCELLANEOUS_MATHEMATICAL_SYMBOLS_A, UnicodeBlock.forName("MISCELLANEOUS_MATHEMATICAL_SYMBOLS_A"));
        assertSame(UnicodeBlock.SUPPLEMENTAL_ARROWS_A, UnicodeBlock.forName("SUPPLEMENTAL_ARROWS_A"));
        assertSame(UnicodeBlock.SUPPLEMENTAL_ARROWS_B, UnicodeBlock.forName("SUPPLEMENTAL_ARROWS_B"));
        assertSame(UnicodeBlock.MISCELLANEOUS_MATHEMATICAL_SYMBOLS_B, UnicodeBlock.forName("MISCELLANEOUS_MATHEMATICAL_SYMBOLS_B"));
        assertSame(UnicodeBlock.SUPPLEMENTAL_MATHEMATICAL_OPERATORS, UnicodeBlock.forName("SUPPLEMENTAL_MATHEMATICAL_OPERATORS"));
        assertSame(UnicodeBlock.MISCELLANEOUS_SYMBOLS_AND_ARROWS, UnicodeBlock.forName("MISCELLANEOUS_SYMBOLS_AND_ARROWS"));
        assertSame(UnicodeBlock.KATAKANA_PHONETIC_EXTENSIONS, UnicodeBlock.forName("KATAKANA_PHONETIC_EXTENSIONS"));
        assertSame(UnicodeBlock.YIJING_HEXAGRAM_SYMBOLS, UnicodeBlock.forName("YIJING_HEXAGRAM_SYMBOLS"));
    }

    @Test
    void unicodeBlockFromVARIATION_SELECTORS() {
        assertSame(UnicodeBlock.VARIATION_SELECTORS, UnicodeBlock.forName("VARIATION_SELECTORS"));
        assertSame(UnicodeBlock.LINEAR_B_SYLLABARY, UnicodeBlock.forName("LINEAR_B_SYLLABARY"));
        assertSame(UnicodeBlock.LINEAR_B_IDEOGRAMS, UnicodeBlock.forName("LINEAR_B_IDEOGRAMS"));
        assertSame(UnicodeBlock.AEGEAN_NUMBERS, UnicodeBlock.forName("AEGEAN_NUMBERS"));
        assertSame(UnicodeBlock.OLD_ITALIC, UnicodeBlock.forName("OLD_ITALIC"));
        assertSame(UnicodeBlock.GOTHIC, UnicodeBlock.forName("GOTHIC"));
        assertSame(UnicodeBlock.UGARITIC, UnicodeBlock.forName("UGARITIC"));
        assertSame(UnicodeBlock.DESERET, UnicodeBlock.forName("DESERET"));
        assertSame(UnicodeBlock.SHAVIAN, UnicodeBlock.forName("SHAVIAN"));
        assertSame(UnicodeBlock.OSMANYA, UnicodeBlock.forName("OSMANYA"));
        assertSame(UnicodeBlock.CYPRIOT_SYLLABARY, UnicodeBlock.forName("CYPRIOT_SYLLABARY"));
        assertSame(UnicodeBlock.BYZANTINE_MUSICAL_SYMBOLS, UnicodeBlock.forName("BYZANTINE_MUSICAL_SYMBOLS"));
        assertSame(UnicodeBlock.MUSICAL_SYMBOLS, UnicodeBlock.forName("MUSICAL_SYMBOLS"));
        assertSame(UnicodeBlock.TAI_XUAN_JING_SYMBOLS, UnicodeBlock.forName("TAI_XUAN_JING_SYMBOLS"));
        assertSame(UnicodeBlock.MATHEMATICAL_ALPHANUMERIC_SYMBOLS, UnicodeBlock.forName("MATHEMATICAL_ALPHANUMERIC_SYMBOLS"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_B, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_B"));
        assertSame(UnicodeBlock.CJK_COMPATIBILITY_IDEOGRAPHS_SUPPLEMENT, UnicodeBlock.forName("CJK_COMPATIBILITY_IDEOGRAPHS_SUPPLEMENT"));
        assertSame(UnicodeBlock.TAGS, UnicodeBlock.forName("TAGS"));
        assertSame(UnicodeBlock.VARIATION_SELECTORS_SUPPLEMENT, UnicodeBlock.forName("VARIATION_SELECTORS_SUPPLEMENT"));
        assertSame(UnicodeBlock.SUPPLEMENTARY_PRIVATE_USE_AREA_A, UnicodeBlock.forName("SUPPLEMENTARY_PRIVATE_USE_AREA_A"));
    }

    @Test
    void unicodeBlockFromSUPPLEMENTARY_PRIVATE_USE_AREA_B() {
        assertSame(UnicodeBlock.SUPPLEMENTARY_PRIVATE_USE_AREA_B, UnicodeBlock.forName("SUPPLEMENTARY_PRIVATE_USE_AREA_B"));
        assertSame(UnicodeBlock.HIGH_SURROGATES, UnicodeBlock.forName("HIGH_SURROGATES"));
        assertSame(UnicodeBlock.HIGH_PRIVATE_USE_SURROGATES, UnicodeBlock.forName("HIGH_PRIVATE_USE_SURROGATES"));
        assertSame(UnicodeBlock.LOW_SURROGATES, UnicodeBlock.forName("LOW_SURROGATES"));
        assertSame(UnicodeBlock.ARABIC_SUPPLEMENT, UnicodeBlock.forName("ARABIC_SUPPLEMENT"));
        assertSame(UnicodeBlock.NKO, UnicodeBlock.forName("NKO"));
        assertSame(UnicodeBlock.SAMARITAN, UnicodeBlock.forName("SAMARITAN"));
        assertSame(UnicodeBlock.MANDAIC, UnicodeBlock.forName("MANDAIC"));
        assertSame(UnicodeBlock.ETHIOPIC_SUPPLEMENT, UnicodeBlock.forName("ETHIOPIC_SUPPLEMENT"));
        assertSame(UnicodeBlock.UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED, UnicodeBlock.forName("UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED"));
        assertSame(UnicodeBlock.NEW_TAI_LUE, UnicodeBlock.forName("NEW_TAI_LUE"));
        assertSame(UnicodeBlock.BUGINESE, UnicodeBlock.forName("BUGINESE"));
        assertSame(UnicodeBlock.TAI_THAM, UnicodeBlock.forName("TAI_THAM"));
        assertSame(UnicodeBlock.BALINESE, UnicodeBlock.forName("BALINESE"));
        assertSame(UnicodeBlock.SUNDANESE, UnicodeBlock.forName("SUNDANESE"));
        assertSame(UnicodeBlock.BATAK, UnicodeBlock.forName("BATAK"));
        assertSame(UnicodeBlock.LEPCHA, UnicodeBlock.forName("LEPCHA"));
        assertSame(UnicodeBlock.OL_CHIKI, UnicodeBlock.forName("OL_CHIKI"));
        assertSame(UnicodeBlock.VEDIC_EXTENSIONS, UnicodeBlock.forName("VEDIC_EXTENSIONS"));
        assertSame(UnicodeBlock.PHONETIC_EXTENSIONS_SUPPLEMENT, UnicodeBlock.forName("PHONETIC_EXTENSIONS_SUPPLEMENT"));
    }

    @Test
    void unicodeBlockFromCOMBINING_DIACRITICAL_MARKS_SUPPLEMENT() {
        assertSame(UnicodeBlock.COMBINING_DIACRITICAL_MARKS_SUPPLEMENT, UnicodeBlock.forName("COMBINING_DIACRITICAL_MARKS_SUPPLEMENT"));
        assertSame(UnicodeBlock.GLAGOLITIC, UnicodeBlock.forName("GLAGOLITIC"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_C, UnicodeBlock.forName("LATIN_EXTENDED_C"));
        assertSame(UnicodeBlock.COPTIC, UnicodeBlock.forName("COPTIC"));
        assertSame(UnicodeBlock.GEORGIAN_SUPPLEMENT, UnicodeBlock.forName("GEORGIAN_SUPPLEMENT"));
        assertSame(UnicodeBlock.TIFINAGH, UnicodeBlock.forName("TIFINAGH"));
        assertSame(UnicodeBlock.ETHIOPIC_EXTENDED, UnicodeBlock.forName("ETHIOPIC_EXTENDED"));
        assertSame(UnicodeBlock.CYRILLIC_EXTENDED_A, UnicodeBlock.forName("CYRILLIC_EXTENDED_A"));
        assertSame(UnicodeBlock.SUPPLEMENTAL_PUNCTUATION, UnicodeBlock.forName("SUPPLEMENTAL_PUNCTUATION"));
        assertSame(UnicodeBlock.CJK_STROKES, UnicodeBlock.forName("CJK_STROKES"));
        assertSame(UnicodeBlock.LISU, UnicodeBlock.forName("LISU"));
        assertSame(UnicodeBlock.VAI, UnicodeBlock.forName("VAI"));
        assertSame(UnicodeBlock.CYRILLIC_EXTENDED_B, UnicodeBlock.forName("CYRILLIC_EXTENDED_B"));
        assertSame(UnicodeBlock.BAMUM, UnicodeBlock.forName("BAMUM"));
        assertSame(UnicodeBlock.MODIFIER_TONE_LETTERS, UnicodeBlock.forName("MODIFIER_TONE_LETTERS"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_D, UnicodeBlock.forName("LATIN_EXTENDED_D"));
        assertSame(UnicodeBlock.SYLOTI_NAGRI, UnicodeBlock.forName("SYLOTI_NAGRI"));
        assertSame(UnicodeBlock.COMMON_INDIC_NUMBER_FORMS, UnicodeBlock.forName("COMMON_INDIC_NUMBER_FORMS"));
        assertSame(UnicodeBlock.PHAGS_PA, UnicodeBlock.forName("PHAGS_PA"));
        assertSame(UnicodeBlock.SAURASHTRA, UnicodeBlock.forName("SAURASHTRA"));
    }

    @Test
    void unicodeBlockFromDEVANAGARI_EXTENDED() {
        assertSame(UnicodeBlock.DEVANAGARI_EXTENDED, UnicodeBlock.forName("DEVANAGARI_EXTENDED"));
        assertSame(UnicodeBlock.KAYAH_LI, UnicodeBlock.forName("KAYAH_LI"));
        assertSame(UnicodeBlock.REJANG, UnicodeBlock.forName("REJANG"));
        assertSame(UnicodeBlock.HANGUL_JAMO_EXTENDED_A, UnicodeBlock.forName("HANGUL_JAMO_EXTENDED_A"));
        assertSame(UnicodeBlock.JAVANESE, UnicodeBlock.forName("JAVANESE"));
        assertSame(UnicodeBlock.CHAM, UnicodeBlock.forName("CHAM"));
        assertSame(UnicodeBlock.MYANMAR_EXTENDED_A, UnicodeBlock.forName("MYANMAR_EXTENDED_A"));
        assertSame(UnicodeBlock.TAI_VIET, UnicodeBlock.forName("TAI_VIET"));
        assertSame(UnicodeBlock.ETHIOPIC_EXTENDED_A, UnicodeBlock.forName("ETHIOPIC_EXTENDED_A"));
        assertSame(UnicodeBlock.MEETEI_MAYEK, UnicodeBlock.forName("MEETEI_MAYEK"));
        assertSame(UnicodeBlock.HANGUL_JAMO_EXTENDED_B, UnicodeBlock.forName("HANGUL_JAMO_EXTENDED_B"));
        assertSame(UnicodeBlock.VERTICAL_FORMS, UnicodeBlock.forName("VERTICAL_FORMS"));
        assertSame(UnicodeBlock.ANCIENT_GREEK_NUMBERS, UnicodeBlock.forName("ANCIENT_GREEK_NUMBERS"));
        assertSame(UnicodeBlock.ANCIENT_SYMBOLS, UnicodeBlock.forName("ANCIENT_SYMBOLS"));
        assertSame(UnicodeBlock.PHAISTOS_DISC, UnicodeBlock.forName("PHAISTOS_DISC"));
        assertSame(UnicodeBlock.LYCIAN, UnicodeBlock.forName("LYCIAN"));
        assertSame(UnicodeBlock.CARIAN, UnicodeBlock.forName("CARIAN"));
        assertSame(UnicodeBlock.OLD_PERSIAN, UnicodeBlock.forName("OLD_PERSIAN"));
        assertSame(UnicodeBlock.IMPERIAL_ARAMAIC, UnicodeBlock.forName("IMPERIAL_ARAMAIC"));
        assertSame(UnicodeBlock.PHOENICIAN, UnicodeBlock.forName("PHOENICIAN"));
    }

    @Test
    void unicodeBlockFromLYDIAN() {
        assertSame(UnicodeBlock.LYDIAN, UnicodeBlock.forName("LYDIAN"));
        assertSame(UnicodeBlock.KHAROSHTHI, UnicodeBlock.forName("KHAROSHTHI"));
        assertSame(UnicodeBlock.OLD_SOUTH_ARABIAN, UnicodeBlock.forName("OLD_SOUTH_ARABIAN"));
        assertSame(UnicodeBlock.AVESTAN, UnicodeBlock.forName("AVESTAN"));
        assertSame(UnicodeBlock.INSCRIPTIONAL_PARTHIAN, UnicodeBlock.forName("INSCRIPTIONAL_PARTHIAN"));
        assertSame(UnicodeBlock.INSCRIPTIONAL_PAHLAVI, UnicodeBlock.forName("INSCRIPTIONAL_PAHLAVI"));
        assertSame(UnicodeBlock.OLD_TURKIC, UnicodeBlock.forName("OLD_TURKIC"));
        assertSame(UnicodeBlock.RUMI_NUMERAL_SYMBOLS, UnicodeBlock.forName("RUMI_NUMERAL_SYMBOLS"));
        assertSame(UnicodeBlock.BRAHMI, UnicodeBlock.forName("BRAHMI"));
        assertSame(UnicodeBlock.KAITHI, UnicodeBlock.forName("KAITHI"));
        assertSame(UnicodeBlock.CUNEIFORM, UnicodeBlock.forName("CUNEIFORM"));
        assertSame(UnicodeBlock.CUNEIFORM_NUMBERS_AND_PUNCTUATION, UnicodeBlock.forName("CUNEIFORM_NUMBERS_AND_PUNCTUATION"));
        assertSame(UnicodeBlock.EGYPTIAN_HIEROGLYPHS, UnicodeBlock.forName("EGYPTIAN_HIEROGLYPHS"));
        assertSame(UnicodeBlock.BAMUM_SUPPLEMENT, UnicodeBlock.forName("BAMUM_SUPPLEMENT"));
        assertSame(UnicodeBlock.KANA_SUPPLEMENT, UnicodeBlock.forName("KANA_SUPPLEMENT"));
        assertSame(UnicodeBlock.ANCIENT_GREEK_MUSICAL_NOTATION, UnicodeBlock.forName("ANCIENT_GREEK_MUSICAL_NOTATION"));
        assertSame(UnicodeBlock.COUNTING_ROD_NUMERALS, UnicodeBlock.forName("COUNTING_ROD_NUMERALS"));
        assertSame(UnicodeBlock.MAHJONG_TILES, UnicodeBlock.forName("MAHJONG_TILES"));
        assertSame(UnicodeBlock.DOMINO_TILES, UnicodeBlock.forName("DOMINO_TILES"));
        assertSame(UnicodeBlock.PLAYING_CARDS, UnicodeBlock.forName("PLAYING_CARDS"));
    }

    @Test
    void unicodeBlockFromENCLOSED_ALPHANUMERIC_SUPPLEMENT() {
        assertSame(UnicodeBlock.ENCLOSED_ALPHANUMERIC_SUPPLEMENT, UnicodeBlock.forName("ENCLOSED_ALPHANUMERIC_SUPPLEMENT"));
        assertSame(UnicodeBlock.ENCLOSED_IDEOGRAPHIC_SUPPLEMENT, UnicodeBlock.forName("ENCLOSED_IDEOGRAPHIC_SUPPLEMENT"));
        assertSame(UnicodeBlock.MISCELLANEOUS_SYMBOLS_AND_PICTOGRAPHS, UnicodeBlock.forName("MISCELLANEOUS_SYMBOLS_AND_PICTOGRAPHS"));
        assertSame(UnicodeBlock.EMOTICONS, UnicodeBlock.forName("EMOTICONS"));
        assertSame(UnicodeBlock.TRANSPORT_AND_MAP_SYMBOLS, UnicodeBlock.forName("TRANSPORT_AND_MAP_SYMBOLS"));
        assertSame(UnicodeBlock.ALCHEMICAL_SYMBOLS, UnicodeBlock.forName("ALCHEMICAL_SYMBOLS"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_C, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_C"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_D, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_D"));
        assertSame(UnicodeBlock.ARABIC_EXTENDED_A, UnicodeBlock.forName("ARABIC_EXTENDED_A"));
        assertSame(UnicodeBlock.SUNDANESE_SUPPLEMENT, UnicodeBlock.forName("SUNDANESE_SUPPLEMENT"));
        assertSame(UnicodeBlock.MEETEI_MAYEK_EXTENSIONS, UnicodeBlock.forName("MEETEI_MAYEK_EXTENSIONS"));
        assertSame(UnicodeBlock.MEROITIC_HIEROGLYPHS, UnicodeBlock.forName("MEROITIC_HIEROGLYPHS"));
        assertSame(UnicodeBlock.MEROITIC_CURSIVE, UnicodeBlock.forName("MEROITIC_CURSIVE"));
        assertSame(UnicodeBlock.SORA_SOMPENG, UnicodeBlock.forName("SORA_SOMPENG"));
        assertSame(UnicodeBlock.CHAKMA, UnicodeBlock.forName("CHAKMA"));
        assertSame(UnicodeBlock.SHARADA, UnicodeBlock.forName("SHARADA"));
        assertSame(UnicodeBlock.TAKRI, UnicodeBlock.forName("TAKRI"));
        assertSame(UnicodeBlock.MIAO, UnicodeBlock.forName("MIAO"));
        assertSame(UnicodeBlock.ARABIC_MATHEMATICAL_ALPHABETIC_SYMBOLS, UnicodeBlock.forName("ARABIC_MATHEMATICAL_ALPHABETIC_SYMBOLS"));
        assertSame(UnicodeBlock.COMBINING_DIACRITICAL_MARKS_EXTENDED, UnicodeBlock.forName("COMBINING_DIACRITICAL_MARKS_EXTENDED"));
    }

    @Test
    void unicodeBlockFromMYANMAR_EXTENDED_B() {
        assertSame(UnicodeBlock.MYANMAR_EXTENDED_B, UnicodeBlock.forName("MYANMAR_EXTENDED_B"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_E, UnicodeBlock.forName("LATIN_EXTENDED_E"));
        assertSame(UnicodeBlock.COPTIC_EPACT_NUMBERS, UnicodeBlock.forName("COPTIC_EPACT_NUMBERS"));
        assertSame(UnicodeBlock.OLD_PERMIC, UnicodeBlock.forName("OLD_PERMIC"));
        assertSame(UnicodeBlock.ELBASAN, UnicodeBlock.forName("ELBASAN"));
        assertSame(UnicodeBlock.CAUCASIAN_ALBANIAN, UnicodeBlock.forName("CAUCASIAN_ALBANIAN"));
        assertSame(UnicodeBlock.LINEAR_A, UnicodeBlock.forName("LINEAR_A"));
        assertSame(UnicodeBlock.PALMYRENE, UnicodeBlock.forName("PALMYRENE"));
        assertSame(UnicodeBlock.NABATAEAN, UnicodeBlock.forName("NABATAEAN"));
        assertSame(UnicodeBlock.OLD_NORTH_ARABIAN, UnicodeBlock.forName("OLD_NORTH_ARABIAN"));
        assertSame(UnicodeBlock.MANICHAEAN, UnicodeBlock.forName("MANICHAEAN"));
        assertSame(UnicodeBlock.PSALTER_PAHLAVI, UnicodeBlock.forName("PSALTER_PAHLAVI"));
        assertSame(UnicodeBlock.MAHAJANI, UnicodeBlock.forName("MAHAJANI"));
        assertSame(UnicodeBlock.SINHALA_ARCHAIC_NUMBERS, UnicodeBlock.forName("SINHALA_ARCHAIC_NUMBERS"));
        assertSame(UnicodeBlock.KHOJKI, UnicodeBlock.forName("KHOJKI"));
        assertSame(UnicodeBlock.KHUDAWADI, UnicodeBlock.forName("KHUDAWADI"));
        assertSame(UnicodeBlock.GRANTHA, UnicodeBlock.forName("GRANTHA"));
        assertSame(UnicodeBlock.TIRHUTA, UnicodeBlock.forName("TIRHUTA"));
        assertSame(UnicodeBlock.SIDDHAM, UnicodeBlock.forName("SIDDHAM"));
        assertSame(UnicodeBlock.MODI, UnicodeBlock.forName("MODI"));
    }

    @Test
    void unicodeBlockFromWARANG_CITI() {
        assertSame(UnicodeBlock.WARANG_CITI, UnicodeBlock.forName("WARANG_CITI"));
        assertSame(UnicodeBlock.PAU_CIN_HAU, UnicodeBlock.forName("PAU_CIN_HAU"));
        assertSame(UnicodeBlock.MRO, UnicodeBlock.forName("MRO"));
        assertSame(UnicodeBlock.BASSA_VAH, UnicodeBlock.forName("BASSA_VAH"));
        assertSame(UnicodeBlock.PAHAWH_HMONG, UnicodeBlock.forName("PAHAWH_HMONG"));
        assertSame(UnicodeBlock.DUPLOYAN, UnicodeBlock.forName("DUPLOYAN"));
        assertSame(UnicodeBlock.SHORTHAND_FORMAT_CONTROLS, UnicodeBlock.forName("SHORTHAND_FORMAT_CONTROLS"));
        assertSame(UnicodeBlock.MENDE_KIKAKUI, UnicodeBlock.forName("MENDE_KIKAKUI"));
        assertSame(UnicodeBlock.ORNAMENTAL_DINGBATS, UnicodeBlock.forName("ORNAMENTAL_DINGBATS"));
        assertSame(UnicodeBlock.GEOMETRIC_SHAPES_EXTENDED, UnicodeBlock.forName("GEOMETRIC_SHAPES_EXTENDED"));
        assertSame(UnicodeBlock.SUPPLEMENTAL_ARROWS_C, UnicodeBlock.forName("SUPPLEMENTAL_ARROWS_C"));
        assertSame(UnicodeBlock.CHEROKEE_SUPPLEMENT, UnicodeBlock.forName("CHEROKEE_SUPPLEMENT"));
        assertSame(UnicodeBlock.HATRAN, UnicodeBlock.forName("HATRAN"));
        assertSame(UnicodeBlock.OLD_HUNGARIAN, UnicodeBlock.forName("OLD_HUNGARIAN"));
        assertSame(UnicodeBlock.MULTANI, UnicodeBlock.forName("MULTANI"));
        assertSame(UnicodeBlock.AHOM, UnicodeBlock.forName("AHOM"));
        assertSame(UnicodeBlock.EARLY_DYNASTIC_CUNEIFORM, UnicodeBlock.forName("EARLY_DYNASTIC_CUNEIFORM"));
        assertSame(UnicodeBlock.ANATOLIAN_HIEROGLYPHS, UnicodeBlock.forName("ANATOLIAN_HIEROGLYPHS"));
        assertSame(UnicodeBlock.SUTTON_SIGNWRITING, UnicodeBlock.forName("SUTTON_SIGNWRITING"));
        assertSame(UnicodeBlock.SUPPLEMENTAL_SYMBOLS_AND_PICTOGRAPHS, UnicodeBlock.forName("SUPPLEMENTAL_SYMBOLS_AND_PICTOGRAPHS"));
    }

    @Test
    void unicodeBlockFromCJK_UNIFIED_IDEOGRAPHS_EXTENSION_E() {
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_E, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_E"));
        assertSame(UnicodeBlock.SYRIAC_SUPPLEMENT, UnicodeBlock.forName("SYRIAC_SUPPLEMENT"));
        assertSame(UnicodeBlock.CYRILLIC_EXTENDED_C, UnicodeBlock.forName("CYRILLIC_EXTENDED_C"));
        assertSame(UnicodeBlock.OSAGE, UnicodeBlock.forName("OSAGE"));
        assertSame(UnicodeBlock.NEWA, UnicodeBlock.forName("NEWA"));
        assertSame(UnicodeBlock.MONGOLIAN_SUPPLEMENT, UnicodeBlock.forName("MONGOLIAN_SUPPLEMENT"));
        assertSame(UnicodeBlock.MARCHEN, UnicodeBlock.forName("MARCHEN"));
        assertSame(UnicodeBlock.IDEOGRAPHIC_SYMBOLS_AND_PUNCTUATION, UnicodeBlock.forName("IDEOGRAPHIC_SYMBOLS_AND_PUNCTUATION"));
        assertSame(UnicodeBlock.TANGUT, UnicodeBlock.forName("TANGUT"));
        assertSame(UnicodeBlock.TANGUT_COMPONENTS, UnicodeBlock.forName("TANGUT_COMPONENTS"));
        assertSame(UnicodeBlock.KANA_EXTENDED_A, UnicodeBlock.forName("KANA_EXTENDED_A"));
        assertSame(UnicodeBlock.GLAGOLITIC_SUPPLEMENT, UnicodeBlock.forName("GLAGOLITIC_SUPPLEMENT"));
        assertSame(UnicodeBlock.ADLAM, UnicodeBlock.forName("ADLAM"));
        assertSame(UnicodeBlock.MASARAM_GONDI, UnicodeBlock.forName("MASARAM_GONDI"));
        assertSame(UnicodeBlock.ZANABAZAR_SQUARE, UnicodeBlock.forName("ZANABAZAR_SQUARE"));
        assertSame(UnicodeBlock.NUSHU, UnicodeBlock.forName("NUSHU"));
        assertSame(UnicodeBlock.SOYOMBO, UnicodeBlock.forName("SOYOMBO"));
        assertSame(UnicodeBlock.BHAIKSUKI, UnicodeBlock.forName("BHAIKSUKI"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_F, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_F"));
        assertSame(UnicodeBlock.GEORGIAN_EXTENDED, UnicodeBlock.forName("GEORGIAN_EXTENDED"));
    }

    @Test
    void unicodeBlockFromHANIFI_ROHINGYA() {
        assertSame(UnicodeBlock.HANIFI_ROHINGYA, UnicodeBlock.forName("HANIFI_ROHINGYA"));
        assertSame(UnicodeBlock.OLD_SOGDIAN, UnicodeBlock.forName("OLD_SOGDIAN"));
        assertSame(UnicodeBlock.SOGDIAN, UnicodeBlock.forName("SOGDIAN"));
        assertSame(UnicodeBlock.DOGRA, UnicodeBlock.forName("DOGRA"));
        assertSame(UnicodeBlock.GUNJALA_GONDI, UnicodeBlock.forName("GUNJALA_GONDI"));
        assertSame(UnicodeBlock.MAKASAR, UnicodeBlock.forName("MAKASAR"));
        assertSame(UnicodeBlock.MEDEFAIDRIN, UnicodeBlock.forName("MEDEFAIDRIN"));
        assertSame(UnicodeBlock.MAYAN_NUMERALS, UnicodeBlock.forName("MAYAN_NUMERALS"));
        assertSame(UnicodeBlock.INDIC_SIYAQ_NUMBERS, UnicodeBlock.forName("INDIC_SIYAQ_NUMBERS"));
        assertSame(UnicodeBlock.CHESS_SYMBOLS, UnicodeBlock.forName("CHESS_SYMBOLS"));
        assertSame(UnicodeBlock.ELYMAIC, UnicodeBlock.forName("ELYMAIC"));
        assertSame(UnicodeBlock.NANDINAGARI, UnicodeBlock.forName("NANDINAGARI"));
        assertSame(UnicodeBlock.TAMIL_SUPPLEMENT, UnicodeBlock.forName("TAMIL_SUPPLEMENT"));
        assertSame(UnicodeBlock.EGYPTIAN_HIEROGLYPH_FORMAT_CONTROLS, UnicodeBlock.forName("EGYPTIAN_HIEROGLYPH_FORMAT_CONTROLS"));
        assertSame(UnicodeBlock.SMALL_KANA_EXTENSION, UnicodeBlock.forName("SMALL_KANA_EXTENSION"));
        assertSame(UnicodeBlock.NYIAKENG_PUACHUE_HMONG, UnicodeBlock.forName("NYIAKENG_PUACHUE_HMONG"));
        assertSame(UnicodeBlock.WANCHO, UnicodeBlock.forName("WANCHO"));
        assertSame(UnicodeBlock.OTTOMAN_SIYAQ_NUMBERS, UnicodeBlock.forName("OTTOMAN_SIYAQ_NUMBERS"));
        assertSame(UnicodeBlock.SYMBOLS_AND_PICTOGRAPHS_EXTENDED_A, UnicodeBlock.forName("SYMBOLS_AND_PICTOGRAPHS_EXTENDED_A"));
        assertSame(UnicodeBlock.YEZIDI, UnicodeBlock.forName("YEZIDI"));
    }

    @Test
    void unicodeBlockFromCHORASMIAN() {
        assertSame(UnicodeBlock.CHORASMIAN, UnicodeBlock.forName("CHORASMIAN"));
        assertSame(UnicodeBlock.DIVES_AKURU, UnicodeBlock.forName("DIVES_AKURU"));
        assertSame(UnicodeBlock.LISU_SUPPLEMENT, UnicodeBlock.forName("LISU_SUPPLEMENT"));
        assertSame(UnicodeBlock.KHITAN_SMALL_SCRIPT, UnicodeBlock.forName("KHITAN_SMALL_SCRIPT"));
        assertSame(UnicodeBlock.TANGUT_SUPPLEMENT, UnicodeBlock.forName("TANGUT_SUPPLEMENT"));
        assertSame(UnicodeBlock.SYMBOLS_FOR_LEGACY_COMPUTING, UnicodeBlock.forName("SYMBOLS_FOR_LEGACY_COMPUTING"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_G, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_G"));
        assertSame(UnicodeBlock.ARABIC_EXTENDED_B, UnicodeBlock.forName("ARABIC_EXTENDED_B"));
        assertSame(UnicodeBlock.VITHKUQI, UnicodeBlock.forName("VITHKUQI"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_F, UnicodeBlock.forName("LATIN_EXTENDED_F"));
        assertSame(UnicodeBlock.OLD_UYGHUR, UnicodeBlock.forName("OLD_UYGHUR"));
        assertSame(UnicodeBlock.UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED_A, UnicodeBlock.forName("UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED_A"));
        assertSame(UnicodeBlock.CYPRO_MINOAN, UnicodeBlock.forName("CYPRO_MINOAN"));
        assertSame(UnicodeBlock.TANGSA, UnicodeBlock.forName("TANGSA"));
        assertSame(UnicodeBlock.KANA_EXTENDED_B, UnicodeBlock.forName("KANA_EXTENDED_B"));
        assertSame(UnicodeBlock.ZNAMENNY_MUSICAL_NOTATION, UnicodeBlock.forName("ZNAMENNY_MUSICAL_NOTATION"));
        assertSame(UnicodeBlock.LATIN_EXTENDED_G, UnicodeBlock.forName("LATIN_EXTENDED_G"));
        assertSame(UnicodeBlock.TOTO, UnicodeBlock.forName("TOTO"));
        assertSame(UnicodeBlock.ETHIOPIC_EXTENDED_B, UnicodeBlock.forName("ETHIOPIC_EXTENDED_B"));
        assertSame(UnicodeBlock.ARABIC_EXTENDED_C, UnicodeBlock.forName("ARABIC_EXTENDED_C"));
    }

    @Test
    void unicodeBlockFromDEVANAGARI_EXTENDED_A() {
        assertSame(UnicodeBlock.DEVANAGARI_EXTENDED_A, UnicodeBlock.forName("DEVANAGARI_EXTENDED_A"));
        assertSame(UnicodeBlock.KAWI, UnicodeBlock.forName("KAWI"));
        assertSame(UnicodeBlock.KAKTOVIK_NUMERALS, UnicodeBlock.forName("KAKTOVIK_NUMERALS"));
        assertSame(UnicodeBlock.CYRILLIC_EXTENDED_D, UnicodeBlock.forName("CYRILLIC_EXTENDED_D"));
        assertSame(UnicodeBlock.NAG_MUNDARI, UnicodeBlock.forName("NAG_MUNDARI"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_H, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_H"));
        assertSame(UnicodeBlock.CJK_UNIFIED_IDEOGRAPHS_EXTENSION_I, UnicodeBlock.forName("CJK_UNIFIED_IDEOGRAPHS_EXTENSION_I"));
        assertSame(UnicodeBlock.TODHRI, UnicodeBlock.forName("TODHRI"));
        assertSame(UnicodeBlock.GARAY, UnicodeBlock.forName("GARAY"));
        assertSame(UnicodeBlock.TULU_TIGALARI, UnicodeBlock.forName("TULU_TIGALARI"));
        assertSame(UnicodeBlock.MYANMAR_EXTENDED_C, UnicodeBlock.forName("MYANMAR_EXTENDED_C"));
        assertSame(UnicodeBlock.SUNUWAR, UnicodeBlock.forName("SUNUWAR"));
        assertSame(UnicodeBlock.EGYPTIAN_HIEROGLYPHS_EXTENDED_A, UnicodeBlock.forName("EGYPTIAN_HIEROGLYPHS_EXTENDED_A"));
        assertSame(UnicodeBlock.GURUNG_KHEMA, UnicodeBlock.forName("GURUNG_KHEMA"));
        assertSame(UnicodeBlock.KIRAT_RAI, UnicodeBlock.forName("KIRAT_RAI"));
        assertSame(UnicodeBlock.SYMBOLS_FOR_LEGACY_COMPUTING_SUPPLEMENT, UnicodeBlock.forName("SYMBOLS_FOR_LEGACY_COMPUTING_SUPPLEMENT"));
        assertSame(UnicodeBlock.OL_ONAL, UnicodeBlock.forName("OL_ONAL"));
    }

    @Test
    void unicodeScriptFromGREEK() {
        assertSame(UnicodeScript.GREEK, UnicodeScript.forName("GREEK"));
        assertSame(UnicodeScript.CYRILLIC, UnicodeScript.forName("CYRILLIC"));
        assertSame(UnicodeScript.ARMENIAN, UnicodeScript.forName("ARMENIAN"));
        assertSame(UnicodeScript.HEBREW, UnicodeScript.forName("HEBREW"));
        assertSame(UnicodeScript.ARABIC, UnicodeScript.forName("ARABIC"));
        assertSame(UnicodeScript.SYRIAC, UnicodeScript.forName("SYRIAC"));
        assertSame(UnicodeScript.THAANA, UnicodeScript.forName("THAANA"));
        assertSame(UnicodeScript.DEVANAGARI, UnicodeScript.forName("DEVANAGARI"));
        assertSame(UnicodeScript.BENGALI, UnicodeScript.forName("BENGALI"));
        assertSame(UnicodeScript.GURMUKHI, UnicodeScript.forName("GURMUKHI"));
        assertSame(UnicodeScript.GUJARATI, UnicodeScript.forName("GUJARATI"));
        assertSame(UnicodeScript.ORIYA, UnicodeScript.forName("ORIYA"));
        assertSame(UnicodeScript.TAMIL, UnicodeScript.forName("TAMIL"));
        assertSame(UnicodeScript.TELUGU, UnicodeScript.forName("TELUGU"));
        assertSame(UnicodeScript.KANNADA, UnicodeScript.forName("KANNADA"));
        assertSame(UnicodeScript.MALAYALAM, UnicodeScript.forName("MALAYALAM"));
        assertSame(UnicodeScript.SINHALA, UnicodeScript.forName("SINHALA"));
        assertSame(UnicodeScript.THAI, UnicodeScript.forName("THAI"));
        assertSame(UnicodeScript.LAO, UnicodeScript.forName("LAO"));
        assertSame(UnicodeScript.TIBETAN, UnicodeScript.forName("TIBETAN"));
    }

    @Test
    void unicodeScriptFromMYANMAR() {
        assertSame(UnicodeScript.MYANMAR, UnicodeScript.forName("MYANMAR"));
        assertSame(UnicodeScript.GEORGIAN, UnicodeScript.forName("GEORGIAN"));
        assertSame(UnicodeScript.HANGUL, UnicodeScript.forName("HANGUL"));
        assertSame(UnicodeScript.ETHIOPIC, UnicodeScript.forName("ETHIOPIC"));
        assertSame(UnicodeScript.CHEROKEE, UnicodeScript.forName("CHEROKEE"));
        assertSame(UnicodeScript.CANADIAN_ABORIGINAL, UnicodeScript.forName("CANADIAN_ABORIGINAL"));
        assertSame(UnicodeScript.OGHAM, UnicodeScript.forName("OGHAM"));
        assertSame(UnicodeScript.RUNIC, UnicodeScript.forName("RUNIC"));
        assertSame(UnicodeScript.KHMER, UnicodeScript.forName("KHMER"));
        assertSame(UnicodeScript.MONGOLIAN, UnicodeScript.forName("MONGOLIAN"));
        assertSame(UnicodeScript.HIRAGANA, UnicodeScript.forName("HIRAGANA"));
        assertSame(UnicodeScript.KATAKANA, UnicodeScript.forName("KATAKANA"));
        assertSame(UnicodeScript.BOPOMOFO, UnicodeScript.forName("BOPOMOFO"));
        assertSame(UnicodeScript.HAN, UnicodeScript.forName("HAN"));
        assertSame(UnicodeScript.YI, UnicodeScript.forName("YI"));
        assertSame(UnicodeScript.OLD_ITALIC, UnicodeScript.forName("OLD_ITALIC"));
        assertSame(UnicodeScript.GOTHIC, UnicodeScript.forName("GOTHIC"));
        assertSame(UnicodeScript.DESERET, UnicodeScript.forName("DESERET"));
        assertSame(UnicodeScript.INHERITED, UnicodeScript.forName("INHERITED"));
        assertSame(UnicodeScript.TAGALOG, UnicodeScript.forName("TAGALOG"));
    }

    @Test
    void unicodeScriptFromHANUNOO() {
        assertSame(UnicodeScript.HANUNOO, UnicodeScript.forName("HANUNOO"));
        assertSame(UnicodeScript.BUHID, UnicodeScript.forName("BUHID"));
        assertSame(UnicodeScript.TAGBANWA, UnicodeScript.forName("TAGBANWA"));
        assertSame(UnicodeScript.LIMBU, UnicodeScript.forName("LIMBU"));
        assertSame(UnicodeScript.TAI_LE, UnicodeScript.forName("TAI_LE"));
        assertSame(UnicodeScript.LINEAR_B, UnicodeScript.forName("LINEAR_B"));
        assertSame(UnicodeScript.UGARITIC, UnicodeScript.forName("UGARITIC"));
        assertSame(UnicodeScript.SHAVIAN, UnicodeScript.forName("SHAVIAN"));
        assertSame(UnicodeScript.OSMANYA, UnicodeScript.forName("OSMANYA"));
        assertSame(UnicodeScript.CYPRIOT, UnicodeScript.forName("CYPRIOT"));
        assertSame(UnicodeScript.BRAILLE, UnicodeScript.forName("BRAILLE"));
        assertSame(UnicodeScript.BUGINESE, UnicodeScript.forName("BUGINESE"));
        assertSame(UnicodeScript.COPTIC, UnicodeScript.forName("COPTIC"));
        assertSame(UnicodeScript.NEW_TAI_LUE, UnicodeScript.forName("NEW_TAI_LUE"));
        assertSame(UnicodeScript.GLAGOLITIC, UnicodeScript.forName("GLAGOLITIC"));
        assertSame(UnicodeScript.TIFINAGH, UnicodeScript.forName("TIFINAGH"));
        assertSame(UnicodeScript.SYLOTI_NAGRI, UnicodeScript.forName("SYLOTI_NAGRI"));
        assertSame(UnicodeScript.OLD_PERSIAN, UnicodeScript.forName("OLD_PERSIAN"));
        assertSame(UnicodeScript.KHAROSHTHI, UnicodeScript.forName("KHAROSHTHI"));
        assertSame(UnicodeScript.BALINESE, UnicodeScript.forName("BALINESE"));
    }

    @Test
    void unicodeScriptFromCUNEIFORM() {
        assertSame(UnicodeScript.CUNEIFORM, UnicodeScript.forName("CUNEIFORM"));
        assertSame(UnicodeScript.PHOENICIAN, UnicodeScript.forName("PHOENICIAN"));
        assertSame(UnicodeScript.PHAGS_PA, UnicodeScript.forName("PHAGS_PA"));
        assertSame(UnicodeScript.NKO, UnicodeScript.forName("NKO"));
        assertSame(UnicodeScript.SUNDANESE, UnicodeScript.forName("SUNDANESE"));
        assertSame(UnicodeScript.BATAK, UnicodeScript.forName("BATAK"));
        assertSame(UnicodeScript.LEPCHA, UnicodeScript.forName("LEPCHA"));
        assertSame(UnicodeScript.OL_CHIKI, UnicodeScript.forName("OL_CHIKI"));
        assertSame(UnicodeScript.VAI, UnicodeScript.forName("VAI"));
        assertSame(UnicodeScript.SAURASHTRA, UnicodeScript.forName("SAURASHTRA"));
        assertSame(UnicodeScript.KAYAH_LI, UnicodeScript.forName("KAYAH_LI"));
        assertSame(UnicodeScript.REJANG, UnicodeScript.forName("REJANG"));
        assertSame(UnicodeScript.LYCIAN, UnicodeScript.forName("LYCIAN"));
        assertSame(UnicodeScript.CARIAN, UnicodeScript.forName("CARIAN"));
        assertSame(UnicodeScript.LYDIAN, UnicodeScript.forName("LYDIAN"));
        assertSame(UnicodeScript.CHAM, UnicodeScript.forName("CHAM"));
        assertSame(UnicodeScript.TAI_THAM, UnicodeScript.forName("TAI_THAM"));
        assertSame(UnicodeScript.TAI_VIET, UnicodeScript.forName("TAI_VIET"));
        assertSame(UnicodeScript.AVESTAN, UnicodeScript.forName("AVESTAN"));
        assertSame(UnicodeScript.EGYPTIAN_HIEROGLYPHS, UnicodeScript.forName("EGYPTIAN_HIEROGLYPHS"));
    }

    @Test
    void unicodeScriptFromSAMARITAN() {
        assertSame(UnicodeScript.SAMARITAN, UnicodeScript.forName("SAMARITAN"));
        assertSame(UnicodeScript.MANDAIC, UnicodeScript.forName("MANDAIC"));
        assertSame(UnicodeScript.LISU, UnicodeScript.forName("LISU"));
        assertSame(UnicodeScript.BAMUM, UnicodeScript.forName("BAMUM"));
        assertSame(UnicodeScript.JAVANESE, UnicodeScript.forName("JAVANESE"));
        assertSame(UnicodeScript.MEETEI_MAYEK, UnicodeScript.forName("MEETEI_MAYEK"));
        assertSame(UnicodeScript.IMPERIAL_ARAMAIC, UnicodeScript.forName("IMPERIAL_ARAMAIC"));
        assertSame(UnicodeScript.OLD_SOUTH_ARABIAN, UnicodeScript.forName("OLD_SOUTH_ARABIAN"));
        assertSame(UnicodeScript.INSCRIPTIONAL_PARTHIAN, UnicodeScript.forName("INSCRIPTIONAL_PARTHIAN"));
        assertSame(UnicodeScript.INSCRIPTIONAL_PAHLAVI, UnicodeScript.forName("INSCRIPTIONAL_PAHLAVI"));
        assertSame(UnicodeScript.OLD_TURKIC, UnicodeScript.forName("OLD_TURKIC"));
        assertSame(UnicodeScript.BRAHMI, UnicodeScript.forName("BRAHMI"));
        assertSame(UnicodeScript.KAITHI, UnicodeScript.forName("KAITHI"));
        assertSame(UnicodeScript.MEROITIC_HIEROGLYPHS, UnicodeScript.forName("MEROITIC_HIEROGLYPHS"));
        assertSame(UnicodeScript.MEROITIC_CURSIVE, UnicodeScript.forName("MEROITIC_CURSIVE"));
        assertSame(UnicodeScript.SORA_SOMPENG, UnicodeScript.forName("SORA_SOMPENG"));
        assertSame(UnicodeScript.CHAKMA, UnicodeScript.forName("CHAKMA"));
        assertSame(UnicodeScript.SHARADA, UnicodeScript.forName("SHARADA"));
        assertSame(UnicodeScript.TAKRI, UnicodeScript.forName("TAKRI"));
        assertSame(UnicodeScript.MIAO, UnicodeScript.forName("MIAO"));
    }

    @Test
    void unicodeScriptFromCAUCASIAN_ALBANIAN() {
        assertSame(UnicodeScript.CAUCASIAN_ALBANIAN, UnicodeScript.forName("CAUCASIAN_ALBANIAN"));
        assertSame(UnicodeScript.BASSA_VAH, UnicodeScript.forName("BASSA_VAH"));
        assertSame(UnicodeScript.DUPLOYAN, UnicodeScript.forName("DUPLOYAN"));
        assertSame(UnicodeScript.ELBASAN, UnicodeScript.forName("ELBASAN"));
        assertSame(UnicodeScript.GRANTHA, UnicodeScript.forName("GRANTHA"));
        assertSame(UnicodeScript.PAHAWH_HMONG, UnicodeScript.forName("PAHAWH_HMONG"));
        assertSame(UnicodeScript.KHOJKI, UnicodeScript.forName("KHOJKI"));
        assertSame(UnicodeScript.LINEAR_A, UnicodeScript.forName("LINEAR_A"));
        assertSame(UnicodeScript.MAHAJANI, UnicodeScript.forName("MAHAJANI"));
        assertSame(UnicodeScript.MANICHAEAN, UnicodeScript.forName("MANICHAEAN"));
        assertSame(UnicodeScript.MENDE_KIKAKUI, UnicodeScript.forName("MENDE_KIKAKUI"));
        assertSame(UnicodeScript.MODI, UnicodeScript.forName("MODI"));
        assertSame(UnicodeScript.MRO, UnicodeScript.forName("MRO"));
        assertSame(UnicodeScript.OLD_NORTH_ARABIAN, UnicodeScript.forName("OLD_NORTH_ARABIAN"));
        assertSame(UnicodeScript.NABATAEAN, UnicodeScript.forName("NABATAEAN"));
        assertSame(UnicodeScript.PALMYRENE, UnicodeScript.forName("PALMYRENE"));
        assertSame(UnicodeScript.PAU_CIN_HAU, UnicodeScript.forName("PAU_CIN_HAU"));
        assertSame(UnicodeScript.OLD_PERMIC, UnicodeScript.forName("OLD_PERMIC"));
        assertSame(UnicodeScript.PSALTER_PAHLAVI, UnicodeScript.forName("PSALTER_PAHLAVI"));
        assertSame(UnicodeScript.SIDDHAM, UnicodeScript.forName("SIDDHAM"));
    }

    @Test
    void unicodeScriptFromKHUDAWADI() {
        assertSame(UnicodeScript.KHUDAWADI, UnicodeScript.forName("KHUDAWADI"));
        assertSame(UnicodeScript.TIRHUTA, UnicodeScript.forName("TIRHUTA"));
        assertSame(UnicodeScript.WARANG_CITI, UnicodeScript.forName("WARANG_CITI"));
        assertSame(UnicodeScript.AHOM, UnicodeScript.forName("AHOM"));
        assertSame(UnicodeScript.ANATOLIAN_HIEROGLYPHS, UnicodeScript.forName("ANATOLIAN_HIEROGLYPHS"));
        assertSame(UnicodeScript.HATRAN, UnicodeScript.forName("HATRAN"));
        assertSame(UnicodeScript.MULTANI, UnicodeScript.forName("MULTANI"));
        assertSame(UnicodeScript.OLD_HUNGARIAN, UnicodeScript.forName("OLD_HUNGARIAN"));
        assertSame(UnicodeScript.SIGNWRITING, UnicodeScript.forName("SIGNWRITING"));
        assertSame(UnicodeScript.ADLAM, UnicodeScript.forName("ADLAM"));
        assertSame(UnicodeScript.BHAIKSUKI, UnicodeScript.forName("BHAIKSUKI"));
        assertSame(UnicodeScript.MARCHEN, UnicodeScript.forName("MARCHEN"));
        assertSame(UnicodeScript.NEWA, UnicodeScript.forName("NEWA"));
        assertSame(UnicodeScript.OSAGE, UnicodeScript.forName("OSAGE"));
        assertSame(UnicodeScript.TANGUT, UnicodeScript.forName("TANGUT"));
        assertSame(UnicodeScript.MASARAM_GONDI, UnicodeScript.forName("MASARAM_GONDI"));
        assertSame(UnicodeScript.NUSHU, UnicodeScript.forName("NUSHU"));
        assertSame(UnicodeScript.SOYOMBO, UnicodeScript.forName("SOYOMBO"));
        assertSame(UnicodeScript.ZANABAZAR_SQUARE, UnicodeScript.forName("ZANABAZAR_SQUARE"));
        assertSame(UnicodeScript.HANIFI_ROHINGYA, UnicodeScript.forName("HANIFI_ROHINGYA"));
    }

    @Test
    void unicodeScriptFromOLD_SOGDIAN() {
        assertSame(UnicodeScript.OLD_SOGDIAN, UnicodeScript.forName("OLD_SOGDIAN"));
        assertSame(UnicodeScript.SOGDIAN, UnicodeScript.forName("SOGDIAN"));
        assertSame(UnicodeScript.DOGRA, UnicodeScript.forName("DOGRA"));
        assertSame(UnicodeScript.GUNJALA_GONDI, UnicodeScript.forName("GUNJALA_GONDI"));
        assertSame(UnicodeScript.MAKASAR, UnicodeScript.forName("MAKASAR"));
        assertSame(UnicodeScript.MEDEFAIDRIN, UnicodeScript.forName("MEDEFAIDRIN"));
        assertSame(UnicodeScript.ELYMAIC, UnicodeScript.forName("ELYMAIC"));
        assertSame(UnicodeScript.NANDINAGARI, UnicodeScript.forName("NANDINAGARI"));
        assertSame(UnicodeScript.NYIAKENG_PUACHUE_HMONG, UnicodeScript.forName("NYIAKENG_PUACHUE_HMONG"));
        assertSame(UnicodeScript.WANCHO, UnicodeScript.forName("WANCHO"));
        assertSame(UnicodeScript.YEZIDI, UnicodeScript.forName("YEZIDI"));
        assertSame(UnicodeScript.CHORASMIAN, UnicodeScript.forName("CHORASMIAN"));
        assertSame(UnicodeScript.DIVES_AKURU, UnicodeScript.forName("DIVES_AKURU"));
        assertSame(UnicodeScript.KHITAN_SMALL_SCRIPT, UnicodeScript.forName("KHITAN_SMALL_SCRIPT"));
        assertSame(UnicodeScript.VITHKUQI, UnicodeScript.forName("VITHKUQI"));
        assertSame(UnicodeScript.OLD_UYGHUR, UnicodeScript.forName("OLD_UYGHUR"));
        assertSame(UnicodeScript.CYPRO_MINOAN, UnicodeScript.forName("CYPRO_MINOAN"));
        assertSame(UnicodeScript.TANGSA, UnicodeScript.forName("TANGSA"));
        assertSame(UnicodeScript.TOTO, UnicodeScript.forName("TOTO"));
        assertSame(UnicodeScript.KAWI, UnicodeScript.forName("KAWI"));
    }

    @Test
    void unicodeScriptFromNAG_MUNDARI() {
        assertSame(UnicodeScript.NAG_MUNDARI, UnicodeScript.forName("NAG_MUNDARI"));
        assertSame(UnicodeScript.TODHRI, UnicodeScript.forName("TODHRI"));
        assertSame(UnicodeScript.GARAY, UnicodeScript.forName("GARAY"));
        assertSame(UnicodeScript.TULU_TIGALARI, UnicodeScript.forName("TULU_TIGALARI"));
        assertSame(UnicodeScript.SUNUWAR, UnicodeScript.forName("SUNUWAR"));
        assertSame(UnicodeScript.GURUNG_KHEMA, UnicodeScript.forName("GURUNG_KHEMA"));
        assertSame(UnicodeScript.KIRAT_RAI, UnicodeScript.forName("KIRAT_RAI"));
        assertSame(UnicodeScript.OL_ONAL, UnicodeScript.forName("OL_ONAL"));
    }
}
