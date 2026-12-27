public final class IntegerParsingProbe {
    public static void main(String[] args) {
        for (String s : new String[] {
                null, "", "-", "+", "0", "-0", "+0", "123", "000007", "-9", "+11",
                "999999999", "-999999999", "+999999999", "1000000000",
                "2147483647", "-2147483648", "2147483648", "4294967295",
                "999999999999999999", "-999999999999999999", "+999999999999999999",
                "9223372036854775807", "-9223372036854775808", "9223372036854775808",
                "18446744073709551615", "18446744073709551616", "１２３", "-4٣",
                "12/", "12:", "1+1", " 2", "2 ", "1\ud800", "a", "101"
        }) {
            for (int radix : new int[] {10, 16, 2, 1}) {
                for (int op = 0; op < (radix == 10 ? 8 : 4); op++) {
                    try {
                        switch (op) {
                            case 0: System.out.println(Integer.parseInt(s, radix)); break;
                            case 1: System.out.println(Long.parseLong(s, radix)); break;
                            case 2: System.out.println(Integer.parseUnsignedInt(s, radix)); break;
                            case 3: System.out.println(Long.parseUnsignedLong(s, radix)); break;
                            case 4: System.out.println(Integer.parseInt(s)); break;
                            case 5: System.out.println(Long.parseLong(s)); break;
                            case 6: System.out.println(Integer.parseUnsignedInt(s)); break;
                            case 7: System.out.println(Long.parseUnsignedLong(s)); break;
                        }
                    } catch (NumberFormatException expected) {
                        System.out.println(expected.getMessage());
                    }
                }
            }
        }
    }
}
