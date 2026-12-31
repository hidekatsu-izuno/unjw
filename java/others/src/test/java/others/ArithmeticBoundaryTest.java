// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class ArithmeticBoundaryTest {
    @Test
    void mathIntExactBoundaries() {
        int min = Integer.MIN_VALUE;
        int max = Integer.MAX_VALUE;
        assertEquals(max - 1, Math.addExact(max, -1));
        assertThrows(ArithmeticException.class, () -> Math.addExact(max, 1));
        assertEquals(min + 1, Math.subtractExact(min, -1));
        assertThrows(ArithmeticException.class, () -> Math.subtractExact(min, 1));
        assertEquals(min, Math.multiplyExact(min, 1));
        assertThrows(ArithmeticException.class, () -> Math.multiplyExact(min, -1));
        assertEquals(min / 2, Math.divideExact(min, 2));
        assertThrows(ArithmeticException.class, () -> Math.divideExact(min, -1));
        assertEquals(min + 1, Math.incrementExact(min));
        assertThrows(ArithmeticException.class, () -> Math.incrementExact(max));
        assertEquals(max - 1, Math.decrementExact(max));
        assertThrows(ArithmeticException.class, () -> Math.decrementExact(min));
        assertEquals(max, Math.absExact(-max));
        assertThrows(ArithmeticException.class, () -> Math.absExact(min));
        assertEquals(-max, Math.negateExact(max));
        assertThrows(ArithmeticException.class, () -> Math.negateExact(min));
        assertEquals(-3, Math.floorDivExact(-7, 3));
        assertThrows(ArithmeticException.class, () -> Math.floorDivExact(min, -1));
        assertEquals(-2, Math.ceilDivExact(-7, 3));
        assertThrows(ArithmeticException.class, () -> Math.ceilDivExact(min, -1));
        assertEquals(-8, Math.powExact(-2, 3));
        assertThrows(ArithmeticException.class, () -> Math.powExact(max, 2));
        assertEquals(8, Math.unsignedPowExact(2, 3));
        assertThrows(ArithmeticException.class, () -> Math.unsignedPowExact(max, 2));
        assertEquals(-1, Math.unsignedMultiplyExact(-1, 1));
        assertThrows(ArithmeticException.class, () -> Math.unsignedMultiplyExact(-1, 2));
    }

    @Test
    void strictmathIntExactBoundaries() {
        int min = Integer.MIN_VALUE;
        int max = Integer.MAX_VALUE;
        assertEquals(max - 1, StrictMath.addExact(max, -1));
        assertThrows(ArithmeticException.class, () -> StrictMath.addExact(max, 1));
        assertEquals(min + 1, StrictMath.subtractExact(min, -1));
        assertThrows(ArithmeticException.class, () -> StrictMath.subtractExact(min, 1));
        assertEquals(min, StrictMath.multiplyExact(min, 1));
        assertThrows(ArithmeticException.class, () -> StrictMath.multiplyExact(min, -1));
        assertEquals(min / 2, StrictMath.divideExact(min, 2));
        assertThrows(ArithmeticException.class, () -> StrictMath.divideExact(min, -1));
        assertEquals(min + 1, StrictMath.incrementExact(min));
        assertThrows(ArithmeticException.class, () -> StrictMath.incrementExact(max));
        assertEquals(max - 1, StrictMath.decrementExact(max));
        assertThrows(ArithmeticException.class, () -> StrictMath.decrementExact(min));
        assertEquals(max, StrictMath.absExact(-max));
        assertThrows(ArithmeticException.class, () -> StrictMath.absExact(min));
        assertEquals(-max, StrictMath.negateExact(max));
        assertThrows(ArithmeticException.class, () -> StrictMath.negateExact(min));
        assertEquals(-3, StrictMath.floorDivExact(-7, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.floorDivExact(min, -1));
        assertEquals(-2, StrictMath.ceilDivExact(-7, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.ceilDivExact(min, -1));
        assertEquals(-8, StrictMath.powExact(-2, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.powExact(max, 2));
        assertEquals(8, StrictMath.unsignedPowExact(2, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.unsignedPowExact(max, 2));
        assertEquals(-1, StrictMath.unsignedMultiplyExact(-1, 1));
        assertThrows(ArithmeticException.class, () -> StrictMath.unsignedMultiplyExact(-1, 2));
    }

    @Test
    void mathLongExactBoundaries() {
        long min = Long.MIN_VALUE;
        long max = Long.MAX_VALUE;
        assertEquals(max - 1, Math.addExact(max, -1));
        assertThrows(ArithmeticException.class, () -> Math.addExact(max, 1));
        assertEquals(min + 1, Math.subtractExact(min, -1));
        assertThrows(ArithmeticException.class, () -> Math.subtractExact(min, 1));
        assertEquals(min, Math.multiplyExact(min, 1));
        assertThrows(ArithmeticException.class, () -> Math.multiplyExact(min, -1));
        assertEquals(min / 2, Math.divideExact(min, 2));
        assertThrows(ArithmeticException.class, () -> Math.divideExact(min, -1));
        assertEquals(min + 1, Math.incrementExact(min));
        assertThrows(ArithmeticException.class, () -> Math.incrementExact(max));
        assertEquals(max - 1, Math.decrementExact(max));
        assertThrows(ArithmeticException.class, () -> Math.decrementExact(min));
        assertEquals(max, Math.absExact(-max));
        assertThrows(ArithmeticException.class, () -> Math.absExact(min));
        assertEquals(-max, Math.negateExact(max));
        assertThrows(ArithmeticException.class, () -> Math.negateExact(min));
        assertEquals(-3, Math.floorDivExact(-7L, 3));
        assertThrows(ArithmeticException.class, () -> Math.floorDivExact(min, -1));
        assertEquals(-2, Math.ceilDivExact(-7L, 3));
        assertThrows(ArithmeticException.class, () -> Math.ceilDivExact(min, -1));
        assertEquals(-8, Math.powExact(-2L, 3));
        assertThrows(ArithmeticException.class, () -> Math.powExact(max, 2));
        assertEquals(8, Math.unsignedPowExact(2L, 3));
        assertThrows(ArithmeticException.class, () -> Math.unsignedPowExact(max, 2));
        assertEquals(-1, Math.unsignedMultiplyExact(-1L, 1));
        assertThrows(ArithmeticException.class, () -> Math.unsignedMultiplyExact(-1L, 2));
    }

    @Test
    void strictmathLongExactBoundaries() {
        long min = Long.MIN_VALUE;
        long max = Long.MAX_VALUE;
        assertEquals(max - 1, StrictMath.addExact(max, -1));
        assertThrows(ArithmeticException.class, () -> StrictMath.addExact(max, 1));
        assertEquals(min + 1, StrictMath.subtractExact(min, -1));
        assertThrows(ArithmeticException.class, () -> StrictMath.subtractExact(min, 1));
        assertEquals(min, StrictMath.multiplyExact(min, 1));
        assertThrows(ArithmeticException.class, () -> StrictMath.multiplyExact(min, -1));
        assertEquals(min / 2, StrictMath.divideExact(min, 2));
        assertThrows(ArithmeticException.class, () -> StrictMath.divideExact(min, -1));
        assertEquals(min + 1, StrictMath.incrementExact(min));
        assertThrows(ArithmeticException.class, () -> StrictMath.incrementExact(max));
        assertEquals(max - 1, StrictMath.decrementExact(max));
        assertThrows(ArithmeticException.class, () -> StrictMath.decrementExact(min));
        assertEquals(max, StrictMath.absExact(-max));
        assertThrows(ArithmeticException.class, () -> StrictMath.absExact(min));
        assertEquals(-max, StrictMath.negateExact(max));
        assertThrows(ArithmeticException.class, () -> StrictMath.negateExact(min));
        assertEquals(-3, StrictMath.floorDivExact(-7L, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.floorDivExact(min, -1));
        assertEquals(-2, StrictMath.ceilDivExact(-7L, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.ceilDivExact(min, -1));
        assertEquals(-8, StrictMath.powExact(-2L, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.powExact(max, 2));
        assertEquals(8, StrictMath.unsignedPowExact(2L, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.unsignedPowExact(max, 2));
        assertEquals(-1, StrictMath.unsignedMultiplyExact(-1L, 1));
        assertThrows(ArithmeticException.class, () -> StrictMath.unsignedMultiplyExact(-1L, 2));
    }

    @Test
    void mathSignedDivision() {
        assertEquals(-3, Math.floorDiv(-7L, 3));
        assertEquals(2, Math.floorMod(-7L, 3));
        assertEquals(-2, Math.ceilDiv(-7L, 3));
        assertEquals(-1, Math.ceilMod(-7L, 3));
        assertEquals(-3, Math.floorDiv(7L, -3));
        assertEquals(-2, Math.floorMod(7L, -3));
        assertEquals(-2, Math.ceilDiv(7L, -3));
        assertEquals(1, Math.ceilMod(7L, -3));
        assertEquals(2, Math.floorDiv(6L, 3));
        assertEquals(0, Math.floorMod(6L, 3));
        assertEquals(2, Math.ceilDiv(6L, 3));
        assertEquals(0, Math.ceilMod(6L, 3));
        assertEquals(-3, Math.floorDiv(-7L, 3L));
        assertEquals(2, Math.floorMod(-7L, 3L));
        assertEquals(-2, Math.ceilDiv(-7L, 3L));
        assertEquals(-1, Math.ceilMod(-7L, 3L));
        assertEquals(-3, Math.floorDiv(7L, -3L));
        assertEquals(-2, Math.floorMod(7L, -3L));
        assertEquals(-2, Math.ceilDiv(7L, -3L));
        assertEquals(1, Math.ceilMod(7L, -3L));
        assertEquals(2, Math.floorDiv(6L, 3L));
        assertEquals(0, Math.floorMod(6L, 3L));
        assertEquals(2, Math.ceilDiv(6L, 3L));
        assertEquals(0, Math.ceilMod(6L, 3L));
        assertEquals(-3, Math.floorDiv(-7, 3));
        assertThrows(ArithmeticException.class, () -> Math.floorDiv(5, 0));
        assertEquals(2, Math.floorMod(-7, 3));
        assertThrows(ArithmeticException.class, () -> Math.floorMod(5, 0));
        assertEquals(-2, Math.ceilDiv(-7, 3));
        assertThrows(ArithmeticException.class, () -> Math.ceilDiv(5, 0));
        assertEquals(-1, Math.ceilMod(-7, 3));
        assertThrows(ArithmeticException.class, () -> Math.ceilMod(5, 0));
    }

    @Test
    void mathWideProductsAndFloatingPoint() {
        assertEquals(-2L, Math.multiplyHigh(Long.MIN_VALUE, 3L));
        assertEquals(-2L, Math.unsignedMultiplyHigh(-1L, -1L));
        assertEquals(4294967296L, Math.multiplyFull(65536, 65536));
        assertEquals(9L, Math.multiplyExact(3L, 3L));
        assertEquals(9L, Math.unsignedMultiplyExact(3L, 3L));
        assertEquals(3, Math.clamp(Long.MAX_VALUE, -3, 3));
        assertEquals(-3L, Math.clamp(Long.MIN_VALUE, -3L, 3L));
        assertEquals(1d, Math.clamp(5d, 0d, 1d));
        assertEquals(-0.0d, Math.min(+0.0d, -0.0d));
        assertEquals(+0.0d, Math.max(-0.0d, +0.0d));
        assertEquals(0.375d, Math.scalb(1.5d, -2));
        assertEquals(2d, Math.fma(2d, 3d, -4d));
        assertEquals(0.0d, Math.abs(-0.0d));
        assertEquals(1f, Math.clamp(5f, 0f, 1f));
        assertEquals(-0.0f, Math.min(+0.0f, -0.0f));
        assertEquals(+0.0f, Math.max(-0.0f, +0.0f));
        assertEquals(0.375f, Math.scalb(1.5f, -2));
        assertEquals(2f, Math.fma(2f, 3f, -4f));
        assertEquals(0.0f, Math.abs(-0.0f));
    }

    @Test
    void strictmathSignedDivision() {
        assertEquals(-3, StrictMath.floorDiv(-7L, 3));
        assertEquals(2, StrictMath.floorMod(-7L, 3));
        assertEquals(-2, StrictMath.ceilDiv(-7L, 3));
        assertEquals(-1, StrictMath.ceilMod(-7L, 3));
        assertEquals(-3, StrictMath.floorDiv(7L, -3));
        assertEquals(-2, StrictMath.floorMod(7L, -3));
        assertEquals(-2, StrictMath.ceilDiv(7L, -3));
        assertEquals(1, StrictMath.ceilMod(7L, -3));
        assertEquals(2, StrictMath.floorDiv(6L, 3));
        assertEquals(0, StrictMath.floorMod(6L, 3));
        assertEquals(2, StrictMath.ceilDiv(6L, 3));
        assertEquals(0, StrictMath.ceilMod(6L, 3));
        assertEquals(-3, StrictMath.floorDiv(-7L, 3L));
        assertEquals(2, StrictMath.floorMod(-7L, 3L));
        assertEquals(-2, StrictMath.ceilDiv(-7L, 3L));
        assertEquals(-1, StrictMath.ceilMod(-7L, 3L));
        assertEquals(-3, StrictMath.floorDiv(7L, -3L));
        assertEquals(-2, StrictMath.floorMod(7L, -3L));
        assertEquals(-2, StrictMath.ceilDiv(7L, -3L));
        assertEquals(1, StrictMath.ceilMod(7L, -3L));
        assertEquals(2, StrictMath.floorDiv(6L, 3L));
        assertEquals(0, StrictMath.floorMod(6L, 3L));
        assertEquals(2, StrictMath.ceilDiv(6L, 3L));
        assertEquals(0, StrictMath.ceilMod(6L, 3L));
        assertEquals(-3, StrictMath.floorDiv(-7, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.floorDiv(5, 0));
        assertEquals(2, StrictMath.floorMod(-7, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.floorMod(5, 0));
        assertEquals(-2, StrictMath.ceilDiv(-7, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.ceilDiv(5, 0));
        assertEquals(-1, StrictMath.ceilMod(-7, 3));
        assertThrows(ArithmeticException.class, () -> StrictMath.ceilMod(5, 0));
    }

    @Test
    void strictmathWideProductsAndFloatingPoint() {
        assertEquals(-2L, StrictMath.multiplyHigh(Long.MIN_VALUE, 3L));
        assertEquals(-2L, StrictMath.unsignedMultiplyHigh(-1L, -1L));
        assertEquals(4294967296L, StrictMath.multiplyFull(65536, 65536));
        assertEquals(9L, StrictMath.multiplyExact(3L, 3L));
        assertEquals(9L, StrictMath.unsignedMultiplyExact(3L, 3L));
        assertEquals(3, StrictMath.clamp(Long.MAX_VALUE, -3, 3));
        assertEquals(-3L, StrictMath.clamp(Long.MIN_VALUE, -3L, 3L));
        assertEquals(1d, StrictMath.clamp(5d, 0d, 1d));
        assertEquals(-0.0d, StrictMath.min(+0.0d, -0.0d));
        assertEquals(+0.0d, StrictMath.max(-0.0d, +0.0d));
        assertEquals(0.375d, StrictMath.scalb(1.5d, -2));
        assertEquals(2d, StrictMath.fma(2d, 3d, -4d));
        assertEquals(0.0d, StrictMath.abs(-0.0d));
        assertEquals(1f, StrictMath.clamp(5f, 0f, 1f));
        assertEquals(-0.0f, StrictMath.min(+0.0f, -0.0f));
        assertEquals(+0.0f, StrictMath.max(-0.0f, +0.0f));
        assertEquals(0.375f, StrictMath.scalb(1.5f, -2));
        assertEquals(2f, StrictMath.fma(2f, 3f, -4f));
        assertEquals(0.0f, StrictMath.abs(-0.0f));
    }
}
