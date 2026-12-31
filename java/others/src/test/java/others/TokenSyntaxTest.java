// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TokenSyntaxTest {
    @Test void restoringNumbersDoesNotReinterpretTheMostRecentToken() throws IOException {
        var tokens = new StreamTokenizer(new StringReader("2.5 813 -0.25"));
        assertEquals(StreamTokenizer.TT_NUMBER, tokens.nextToken());
        assertEquals(2.5, tokens.nval);
        tokens.ordinaryChars('0', '9');
        assertEquals('8', tokens.nextToken());
        tokens.pushBack();
        tokens.parseNumbers();
        assertEquals('8', tokens.nextToken());
        assertEquals(StreamTokenizer.TT_NUMBER, tokens.nextToken());
        assertEquals(13, tokens.nval);
        assertEquals(StreamTokenizer.TT_NUMBER, tokens.nextToken());
        assertEquals(-0.25, tokens.nval);
        assertEquals(StreamTokenizer.TT_EOF, tokens.nextToken());
    }
}
