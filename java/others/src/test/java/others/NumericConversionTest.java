// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class NumericConversionTest {

    @Test
    void checkBoolean() throws Exception {
        assertEquals("true", new java.lang.Boolean(true).toString());
        assertEquals("false", new java.lang.Boolean("23").toString());
        assertEquals("false", new java.lang.Boolean("-3").toString());
        assertEquals(1231, java.lang.Boolean.hashCode(true));
    }

    @Test
    void checkByte() throws Exception {
        assertEquals("2", java.lang.Byte.toString((byte) 2));
        assertEquals("Optional[DynamicConstantDesc[ConstantBootstraps::explicitCast(3)byte]]", java.lang.Byte.valueOf((byte) 3).describeConstable().toString());
        assertEquals((byte) 17, java.lang.Byte.valueOf("23", 7));
        assertThrows(java.lang.NumberFormatException.class, () -> java.lang.Byte.valueOf("-3", -3));
        assertEquals("2", new java.lang.Byte((byte) 2).toString());
        assertEquals("23", new java.lang.Byte("23").toString());
        assertEquals("-3", new java.lang.Byte("-3").toString());
        assertEquals((short) 3, java.lang.Byte.valueOf((byte) 3).shortValue());
        assertEquals(3, java.lang.Byte.valueOf((byte) 3).intValue());
        assertEquals(3.0f, java.lang.Byte.valueOf((byte) 3).floatValue());
        assertEquals(3.0d, java.lang.Byte.valueOf((byte) 3).doubleValue());
        assertEquals("3", java.lang.Byte.valueOf((byte) 3).toString());
        assertEquals(3, java.lang.Byte.valueOf((byte) 3).hashCode());
        assertEquals(2, java.lang.Byte.hashCode((byte) 2));
        assertEquals(false, java.lang.Byte.valueOf((byte) 3).equals("sample"));
        assertEquals(0, java.lang.Byte.valueOf((byte) 3).compareTo((byte) 3));
        assertEquals(0, java.lang.Byte.compareUnsigned((byte) 2, (byte) 2));
    }

    @Test
    void checkCharacter() throws Exception {
        assertEquals("A", new java.lang.Character('A').toString());
        assertEquals("\ud800", new java.lang.Character('\uD800').toString());
        assertEquals(65, java.lang.Character.hashCode('A'));
        assertEquals(55296, java.lang.Character.hashCode('\uD800'));
        assertEquals("\ud801\udc00", java.lang.Character.toString(0x10400));
        assertEquals("\ud83d\ude42", java.lang.Character.toString(0x1F642));
        assertEquals(true, java.lang.Character.isValidCodePoint(0x10400));
        assertEquals(true, java.lang.Character.isValidCodePoint(0x1F642));
        assertEquals(false, java.lang.Character.isBmpCodePoint(0x10400));
        assertEquals(false, java.lang.Character.isBmpCodePoint(0x1F642));
        assertEquals(true, java.lang.Character.isSupplementaryCodePoint(0x10400));
        assertEquals(true, java.lang.Character.isSupplementaryCodePoint(0x1F642));
        assertEquals(false, java.lang.Character.isHighSurrogate('A'));
        assertEquals(true, java.lang.Character.isHighSurrogate('\uD800'));
        assertEquals(false, java.lang.Character.isLowSurrogate('A'));
        assertEquals(false, java.lang.Character.isLowSurrogate('\uD800'));
        assertEquals(false, java.lang.Character.isSurrogate('A'));
        assertEquals(true, java.lang.Character.isSurrogate('\uD800'));
        assertEquals(false, java.lang.Character.isSurrogatePair('A', '\uDE42'));
        assertEquals(true, java.lang.Character.isSurrogatePair('\uD800', '\uDE42'));
        assertEquals(-56490430, java.lang.Character.toCodePoint('A', '\uDE42'));
        assertEquals(66114, java.lang.Character.toCodePoint('\uD800', '\uDE42'));
        assertEquals((char) 55297, java.lang.Character.highSurrogate(0x10400));
        assertEquals((char) 55357, java.lang.Character.highSurrogate(0x1F642));
        assertEquals((char) 56320, java.lang.Character.lowSurrogate(0x10400));
        assertEquals((char) 56898, java.lang.Character.lowSurrogate(0x1F642));
        assertEquals(false, java.lang.Character.isLowerCase(0x10400));
        assertEquals(false, java.lang.Character.isLowerCase(0x1F642));
        assertEquals(true, java.lang.Character.isUpperCase('A'));
        assertEquals(false, java.lang.Character.isUpperCase('\uD800'));
    }

    @Test
    void checkCharacter3() throws Exception {
        assertEquals(false, java.lang.Character.isTitleCase(0x10400));
        assertEquals(false, java.lang.Character.isTitleCase(0x1F642));
        assertEquals(true, java.lang.Character.isDefined('A'));
        assertEquals(true, java.lang.Character.isDefined('\uD800'));
        assertEquals(true, java.lang.Character.isLetter('A'));
        assertEquals(false, java.lang.Character.isLetter('\uD800'));
        assertEquals(true, java.lang.Character.isLetterOrDigit('A'));
        assertEquals(false, java.lang.Character.isLetterOrDigit('\uD800'));
        assertEquals(true, java.lang.Character.isJavaIdentifierStart('A'));
        assertEquals(false, java.lang.Character.isJavaIdentifierStart('\uD800'));
        assertEquals(true, java.lang.Character.isJavaIdentifierPart('A'));
        assertEquals(false, java.lang.Character.isJavaIdentifierPart('\uD800'));
        assertEquals(true, java.lang.Character.isUnicodeIdentifierStart('A'));
        assertEquals(false, java.lang.Character.isUnicodeIdentifierStart('\uD800'));
        assertEquals(true, java.lang.Character.isUnicodeIdentifierPart('A'));
        assertEquals(false, java.lang.Character.isUnicodeIdentifierPart('\uD800'));
        assertEquals(false, java.lang.Character.isIdentifierIgnorable('A'));
        assertEquals(false, java.lang.Character.isIdentifierIgnorable('\uD800'));
        assertEquals(false, java.lang.Character.isEmoji(0x10400));
        assertEquals(true, java.lang.Character.isEmoji(0x1F642));
        assertEquals(false, java.lang.Character.isEmojiPresentation(0x10400));
        assertEquals(true, java.lang.Character.isEmojiPresentation(0x1F642));
        assertEquals(false, java.lang.Character.isEmojiModifier(0x10400));
        assertEquals(false, java.lang.Character.isEmojiModifier(0x1F642));
        assertEquals(false, java.lang.Character.isEmojiModifierBase(0x10400));
        assertEquals(false, java.lang.Character.isEmojiModifierBase(0x1F642));
        assertEquals(false, java.lang.Character.isEmojiComponent(0x10400));
        assertEquals(false, java.lang.Character.isEmojiComponent(0x1F642));
        assertEquals(false, java.lang.Character.isExtendedPictographic(0x10400));
        assertEquals(true, java.lang.Character.isExtendedPictographic(0x1F642));
    }

    @Test
    void checkCharacter4() throws Exception {
        assertEquals((char) 97, java.lang.Character.toLowerCase('A'));
        assertEquals((char) 55296, java.lang.Character.toLowerCase('\uD800'));
        assertEquals((char) 65, java.lang.Character.toTitleCase('A'));
        assertEquals((char) 55296, java.lang.Character.toTitleCase('\uD800'));
        assertEquals(10, java.lang.Character.getNumericValue('A'));
        assertEquals(-1, java.lang.Character.getNumericValue('\uD800'));
        assertEquals(false, java.lang.Character.isSpaceChar('A'));
        assertEquals(false, java.lang.Character.isSpaceChar('\uD800'));
        assertEquals(false, java.lang.Character.isISOControl('A'));
        assertEquals(false, java.lang.Character.isISOControl('\uD800'));
        assertEquals(1, java.lang.Character.getType('A'));
        assertEquals(19, java.lang.Character.getType('\uD800'));
        assertEquals((byte) 0, java.lang.Character.getDirectionality('A'));
        assertEquals((byte) 0, java.lang.Character.getDirectionality('\uD800'));
        assertEquals(false, java.lang.Character.isMirrored('A'));
        assertEquals(false, java.lang.Character.isMirrored('\uD800'));
    }

    @Test
    void java_lang_Double() throws Exception {
        assertEquals("-3.5", new java.lang.Double(-3.5d).toString());
        assertEquals("65536.0", new java.lang.Double(65536.0d).toString());
        assertEquals("23.0", new java.lang.Double("23").toString());
        assertEquals("-3.0", new java.lang.Double("-3").toString());
        assertEquals(false, java.lang.Double.valueOf(3.5d).isNaN());
        assertEquals(false, java.lang.Double.valueOf(3.5d).isInfinite());
        assertEquals("3.5", java.lang.Double.valueOf(3.5d).toString());
        assertEquals((byte) 3, java.lang.Double.valueOf(3.5d).byteValue());
        assertEquals((short) 3, java.lang.Double.valueOf(3.5d).shortValue());
        assertEquals(-1072955392, java.lang.Double.hashCode(-3.5d));
        assertEquals(1089470464, java.lang.Double.hashCode(65536.0d));
        assertEquals(0, java.lang.Double.valueOf(3.5d).compareTo(3.5d));
    }

    @Test
    void java_lang_Float() throws Exception {
        assertEquals("3.5", java.lang.Float.toString(3.5f));
        assertEquals("-0.0", java.lang.Float.toString(-0.0f));
        assertEquals(true, java.lang.Float.isFinite(3.5f));
        assertEquals(true, java.lang.Float.isFinite(-0.0f));
        assertEquals("3.5", new java.lang.Float(3.5f).toString());
        assertEquals("-0.0", new java.lang.Float(-0.0f).toString());
        assertEquals("23.0", new java.lang.Float("23").toString());
        assertEquals("-3.0", new java.lang.Float("-3").toString());
        assertEquals(false, java.lang.Float.valueOf(0.5f).isNaN());
        assertEquals(false, java.lang.Float.valueOf(0.5f).isInfinite());
        assertEquals((byte) 0, java.lang.Float.valueOf(0.5f).byteValue());
        assertEquals((short) 0, java.lang.Float.valueOf(0.5f).shortValue());
        assertEquals(0, java.lang.Float.valueOf(0.5f).intValue());
        assertEquals(0L, java.lang.Float.valueOf(0.5f).longValue());
        assertEquals(0.5d, java.lang.Float.valueOf(0.5f).doubleValue());
        assertEquals(1056964608, java.lang.Float.valueOf(0.5f).hashCode());
        assertEquals(1080033280, java.lang.Float.hashCode(3.5f));
        assertEquals(-2147483648, java.lang.Float.hashCode(-0.0f));
        assertEquals(1.1920929E-7f, java.lang.Float.float16ToFloat((short) 2));
        assertEquals((short) 17152, java.lang.Float.floatToFloat16(3.5f));
        assertEquals((short) -32768, java.lang.Float.floatToFloat16(-0.0f));
        assertEquals(0, java.lang.Float.valueOf(0.5f).compareTo(0.5f));
    }

    @Test
    void checkInteger() throws Exception {
        assertEquals("7", java.lang.Integer.toOctalString(7));
        assertEquals("37777777775", java.lang.Integer.toOctalString(-3));
        assertEquals("7", new java.lang.Integer(7).toString());
        assertEquals("-3", new java.lang.Integer(-3).toString());
        assertEquals("23", new java.lang.Integer("23").toString());
        assertEquals("-3", new java.lang.Integer("-3").toString());
        assertEquals((short) 23, java.lang.Integer.valueOf(23).shortValue());
        assertEquals(23.0f, java.lang.Integer.valueOf(23).floatValue());
        assertEquals(4, java.lang.Integer.highestOneBit(7));
        assertEquals(-2147483648, java.lang.Integer.highestOneBit(-3));
        assertEquals(1, java.lang.Integer.lowestOneBit(7));
        assertEquals(1, java.lang.Integer.lowestOneBit(-3));
        assertEquals(29, java.lang.Integer.numberOfLeadingZeros(7));
        assertEquals(0, java.lang.Integer.numberOfLeadingZeros(-3));
        assertEquals(0, java.lang.Integer.numberOfTrailingZeros(7));
        assertEquals(0, java.lang.Integer.numberOfTrailingZeros(-3));
        assertEquals(3, java.lang.Integer.bitCount(7));
        assertEquals(31, java.lang.Integer.bitCount(-3));
        assertEquals(234881024, java.lang.Integer.rotateRight(7, 7));
        assertEquals(-17, java.lang.Integer.rotateRight(-3, -3));
        assertEquals(7, java.lang.Integer.compress(7, 7));
        assertEquals(2147483647, java.lang.Integer.compress(-3, -3));
        assertEquals(7, java.lang.Integer.expand(7, 7));
        assertEquals(-7, java.lang.Integer.expand(-3, -3));
    }

    @Test
    void checkLong() throws Exception {
        assertEquals("101010", java.lang.Long.toBinaryString(42L));
        assertEquals("1111111111111111111111111111111111111111111111111111111111111101", java.lang.Long.toBinaryString(-3L));
        assertEquals("42", new java.lang.Long(42L).toString());
        assertEquals("-3", new java.lang.Long(-3L).toString());
        assertEquals("23", new java.lang.Long("23").toString());
        assertEquals("-3", new java.lang.Long("-3").toString());
        assertEquals((byte) 4, java.lang.Long.valueOf(4L).byteValue());
        assertEquals((short) 4, java.lang.Long.valueOf(4L).shortValue());
        assertEquals(4.0f, java.lang.Long.valueOf(4L).floatValue());
        assertEquals(0, java.lang.Long.valueOf(4L).compareTo(4L));
        assertEquals(0, java.lang.Long.compare(42L, 42L));
        assertEquals(0, java.lang.Long.compare(-3L, -3L));
        assertEquals(32L, java.lang.Long.highestOneBit(42L));
        assertEquals(-9223372036854775808L, java.lang.Long.highestOneBit(-3L));
        assertEquals(2L, java.lang.Long.lowestOneBit(42L));
        assertEquals(1L, java.lang.Long.lowestOneBit(-3L));
        assertEquals(58, java.lang.Long.numberOfLeadingZeros(42L));
        assertEquals(0, java.lang.Long.numberOfLeadingZeros(-3L));
        assertEquals(1, java.lang.Long.numberOfTrailingZeros(42L));
        assertEquals(0, java.lang.Long.numberOfTrailingZeros(-3L));
        assertEquals(3, java.lang.Long.bitCount(42L));
        assertEquals(63, java.lang.Long.bitCount(-3L));
        assertEquals(5376L, java.lang.Long.rotateLeft(42L, 7));
        assertEquals(-4611686018427387905L, java.lang.Long.rotateLeft(-3L, -3));
        assertEquals(6052837899185946624L, java.lang.Long.rotateRight(42L, 7));
        assertEquals(-17L, java.lang.Long.rotateRight(-3L, -3));
        assertEquals(7L, java.lang.Long.compress(42L, 42L));
        assertEquals(9223372036854775807L, java.lang.Long.compress(-3L, -3L));
        assertEquals(8L, java.lang.Long.expand(42L, 42L));
        assertEquals(-7L, java.lang.Long.expand(-3L, -3L));
    }

    @Test
    void checkLong9() throws Exception {
        assertEquals(1, java.lang.Long.signum(42L));
        assertEquals(-1, java.lang.Long.signum(-3L));
    }

    @Test
    void checkMath() throws Exception {
        assertEquals(-4.0d, java.lang.Math.rint(-3.5d));
        assertEquals(65536.0d, java.lang.Math.rint(65536.0d));
    }

    @Test
    void checkShort() throws Exception {
        assertEquals("2", java.lang.Short.toString((short) 2));
        assertEquals((short) 23, java.lang.Short.valueOf("23"));
        assertEquals((short) -3, java.lang.Short.valueOf("-3"));
        assertEquals("Optional[DynamicConstantDesc[ConstantBootstraps::explicitCast(1)short]]", java.lang.Short.valueOf((short) 1).describeConstable().toString());
        assertEquals("2", new java.lang.Short((short) 2).toString());
        assertEquals("23", new java.lang.Short("23").toString());
        assertEquals("-3", new java.lang.Short("-3").toString());
        assertEquals((byte) 1, java.lang.Short.valueOf((short) 1).byteValue());
        assertEquals(1, java.lang.Short.valueOf((short) 1).intValue());
        assertEquals(1L, java.lang.Short.valueOf((short) 1).longValue());
        assertEquals(1.0f, java.lang.Short.valueOf((short) 1).floatValue());
        assertEquals(1.0d, java.lang.Short.valueOf((short) 1).doubleValue());
        assertEquals("1", java.lang.Short.valueOf((short) 1).toString());
        assertEquals(1, java.lang.Short.valueOf((short) 1).hashCode());
        assertEquals(2, java.lang.Short.hashCode((short) 2));
        assertEquals(0, java.lang.Short.valueOf((short) 1).compareTo((short) 1));
        assertEquals(0, java.lang.Short.compare((short) 2, (short) 2));
        assertEquals(0, java.lang.Short.compareUnsigned((short) 2, (short) 2));
    }

    @Test
    void checkStrictMath() throws Exception {
        assertEquals(-3.0d, java.lang.StrictMath.ceil(-3.5d));
        assertEquals(65536.0d, java.lang.StrictMath.ceil(65536.0d));
        assertEquals(-4.0d, java.lang.StrictMath.floor(-3.5d));
        assertEquals(65536.0d, java.lang.StrictMath.floor(65536.0d));
        assertEquals(42, java.lang.StrictMath.toIntExact(42L));
        assertEquals(-3, java.lang.StrictMath.toIntExact(-3L));
        assertEquals(7, java.lang.StrictMath.abs(7));
        assertEquals(3, java.lang.StrictMath.abs(-3));
        assertEquals(7, java.lang.StrictMath.max(7, 7));
        assertEquals(-3, java.lang.StrictMath.max(-3, -3));
        assertEquals(42L, java.lang.StrictMath.max(42L, 42L));
        assertEquals(-3L, java.lang.StrictMath.max(-3L, -3L));
        assertEquals(7, java.lang.StrictMath.min(7, 7));
        assertEquals(-3, java.lang.StrictMath.min(-3, -3));
        assertEquals(42L, java.lang.StrictMath.min(42L, 42L));
        assertEquals(-3L, java.lang.StrictMath.min(-3L, -3L));
    }

    @Test
    void checkExactConversionsSupport() throws Exception {
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isIntToByteExact(16777217));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isIntToByteExact(-3));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isIntToShortExact(16777217));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isIntToShortExact(-3));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isIntToCharExact(16777217));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isIntToCharExact(-3));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isIntToFloatExact(16777217));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isIntToFloatExact(-3));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToByteExact(9007199254740993L));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isLongToByteExact(-3L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToShortExact(9007199254740993L));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isLongToShortExact(-3L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToCharExact(9007199254740993L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToCharExact(-3L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToIntExact(9007199254740993L));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isLongToIntExact(-3L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToFloatExact(9007199254740993L));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isLongToFloatExact(-3L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isLongToDoubleExact(9007199254740993L));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isLongToDoubleExact(-3L));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToByteExact(Float.NaN));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToByteExact(-0.0f));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToShortExact(Float.NaN));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToShortExact(-0.0f));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToCharExact(Float.NaN));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToCharExact(-0.0f));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToIntExact(Float.NaN));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToIntExact(-0.0f));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToLongExact(Float.NaN));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isFloatToLongExact(-0.0f));
    }

    @Test
    void checkExactConversionsSupport14() throws Exception {
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToByteExact(Double.POSITIVE_INFINITY));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToByteExact(65536.0d));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToShortExact(Double.POSITIVE_INFINITY));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToShortExact(65536.0d));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToCharExact(Double.POSITIVE_INFINITY));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToCharExact(65536.0d));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToIntExact(Double.POSITIVE_INFINITY));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isDoubleToIntExact(65536.0d));
        assertEquals(false, java.lang.runtime.ExactConversionsSupport.isDoubleToLongExact(Double.POSITIVE_INFINITY));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isDoubleToLongExact(65536.0d));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isDoubleToFloatExact(Double.POSITIVE_INFINITY));
        assertEquals(true, java.lang.runtime.ExactConversionsSupport.isDoubleToFloatExact(65536.0d));
    }

    @Test
    void checkBigInteger() throws Exception {
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> new java.math.BigInteger(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 7, 7).toString());
        assertThrows(java.lang.IndexOutOfBoundsException.class, () -> new java.math.BigInteger(new byte[]{(byte) 2, (byte) 2, (byte) 2}, -3, -3).toString());
        assertThrows(java.lang.NumberFormatException.class, () -> new java.math.BigInteger(7, new byte[]{(byte) 2, (byte) 2, (byte) 2}, 7, 7).toString());
        assertThrows(java.lang.NumberFormatException.class, () -> new java.math.BigInteger(-3, new byte[]{(byte) 2, (byte) 2, (byte) 2}, -3, -3).toString());
        assertThrows(java.lang.NumberFormatException.class, () -> new java.math.BigInteger(7, new byte[]{(byte) 2, (byte) 2, (byte) 2}).toString());
        assertThrows(java.lang.NumberFormatException.class, () -> new java.math.BigInteger(-3, new byte[]{(byte) 2, (byte) 2, (byte) 2}).toString());
        assertEquals("17", new java.math.BigInteger("23", 7).toString());
        assertThrows(java.lang.NumberFormatException.class, () -> new java.math.BigInteger("-3", -3).toString());
        assertEquals("41", java.math.BigInteger.valueOf(123).divide(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-5", java.math.BigInteger.valueOf(-17).divide(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("[[41, 0]]", java.util.Arrays.deepToString(new Object[]{java.math.BigInteger.valueOf(123).divideAndRemainder(java.math.BigInteger.valueOf(3))}));
        assertEquals("[[-5, -2]]", java.util.Arrays.deepToString(new Object[]{java.math.BigInteger.valueOf(-17).divideAndRemainder(java.math.BigInteger.valueOf(3))}));
        assertEquals("0", java.math.BigInteger.valueOf(123).remainder(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-2", java.math.BigInteger.valueOf(-17).remainder(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("11", java.math.BigInteger.valueOf(123).sqrt().toString());
        assertThrows(java.lang.ArithmeticException.class, () -> java.math.BigInteger.valueOf(-17).sqrt());
        assertEquals("[[11, 2]]", java.util.Arrays.deepToString(new Object[]{java.math.BigInteger.valueOf(123).sqrtAndRemainder()}));
        assertThrows(java.lang.ArithmeticException.class, () -> java.math.BigInteger.valueOf(-17).sqrtAndRemainder());
        assertEquals("3", java.math.BigInteger.valueOf(123).gcd(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("1", java.math.BigInteger.valueOf(-17).gcd(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("123", java.math.BigInteger.valueOf(123).abs().toString());
        assertEquals("17", java.math.BigInteger.valueOf(-17).abs().toString());
        assertEquals("3", java.math.BigInteger.valueOf(123).and(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("3", java.math.BigInteger.valueOf(-17).and(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("123", java.math.BigInteger.valueOf(123).or(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-17", java.math.BigInteger.valueOf(-17).or(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("120", java.math.BigInteger.valueOf(123).xor(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-20", java.math.BigInteger.valueOf(-17).xor(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-124", java.math.BigInteger.valueOf(123).not().toString());
        assertEquals("16", java.math.BigInteger.valueOf(-17).not().toString());
    }

    @Test
    void checkBigInteger16() throws Exception {
        assertEquals("120", java.math.BigInteger.valueOf(123).andNot(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-20", java.math.BigInteger.valueOf(-17).andNot(java.math.BigInteger.valueOf(3)).toString());
        assertEquals(false, java.math.BigInteger.valueOf(123).testBit(7));
        assertThrows(java.lang.ArithmeticException.class, () -> java.math.BigInteger.valueOf(-17).testBit(-3));
        assertEquals("251", java.math.BigInteger.valueOf(123).setBit(7).toString());
        assertThrows(java.lang.ArithmeticException.class, () -> java.math.BigInteger.valueOf(-17).setBit(-3));
        assertEquals("123", java.math.BigInteger.valueOf(123).clearBit(7).toString());
        assertThrows(java.lang.ArithmeticException.class, () -> java.math.BigInteger.valueOf(-17).clearBit(-3));
        assertEquals("251", java.math.BigInteger.valueOf(123).flipBit(7).toString());
        assertThrows(java.lang.ArithmeticException.class, () -> java.math.BigInteger.valueOf(-17).flipBit(-3));
        assertEquals(0, java.math.BigInteger.valueOf(123).getLowestSetBit());
        assertEquals(0, java.math.BigInteger.valueOf(-17).getLowestSetBit());
        assertEquals(6, java.math.BigInteger.valueOf(123).bitCount());
        assertEquals(1, java.math.BigInteger.valueOf(-17).bitCount());
        assertEquals("3", java.math.BigInteger.valueOf(123).min(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("-17", java.math.BigInteger.valueOf(-17).min(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("123", java.math.BigInteger.valueOf(123).max(java.math.BigInteger.valueOf(3)).toString());
        assertEquals("3", java.math.BigInteger.valueOf(-17).max(java.math.BigInteger.valueOf(3)).toString());
        assertEquals(123, java.math.BigInteger.valueOf(123).intValue());
        assertEquals(-17, java.math.BigInteger.valueOf(-17).intValue());
        assertEquals(123L, java.math.BigInteger.valueOf(123).longValue());
        assertEquals(-17L, java.math.BigInteger.valueOf(-17).longValue());
        assertEquals(123.0f, java.math.BigInteger.valueOf(123).floatValue());
        assertEquals(-17.0f, java.math.BigInteger.valueOf(-17).floatValue());
        assertEquals(123.0d, java.math.BigInteger.valueOf(123).doubleValue());
        assertEquals(-17.0d, java.math.BigInteger.valueOf(-17).doubleValue());
        assertEquals(123L, java.math.BigInteger.valueOf(123).longValueExact());
        assertEquals(-17L, java.math.BigInteger.valueOf(-17).longValueExact());
        assertEquals(123, java.math.BigInteger.valueOf(123).intValueExact());
        assertEquals(-17, java.math.BigInteger.valueOf(-17).intValueExact());
    }

    @Test
    void checkBigInteger17() throws Exception {
        assertEquals((short) 123, java.math.BigInteger.valueOf(123).shortValueExact());
        assertEquals((short) -17, java.math.BigInteger.valueOf(-17).shortValueExact());
        assertEquals((byte) 123, java.math.BigInteger.valueOf(123).byteValueExact());
        assertEquals((byte) -17, java.math.BigInteger.valueOf(-17).byteValueExact());
    }
}
