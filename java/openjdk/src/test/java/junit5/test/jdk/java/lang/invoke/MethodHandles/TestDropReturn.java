/*
 * Copyright (c) 2020, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */

/*
 * @test
 * @bug 8255398
 * @run testng TestDropReturn
 */




import openjdk.ValueAssertions;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;

import static java.lang.invoke.MethodType.methodType;

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class TestDropReturn {

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("dropReturnCases")
    public void testDropReturn(Class<?> cls, Object testValue) throws Throwable {
        MethodHandle mh = MethodHandles.identity(cls);
        ValueAssertions.assertValueEquals(mh.type(), methodType(cls, cls));
        Object x = mh.invoke(testValue);
        ValueAssertions.assertValueEquals(x, testValue);

        mh = MethodHandles.dropReturn(mh);
        ValueAssertions.assertValueEquals(mh.type(), methodType(void.class, cls));
        mh.invoke(testValue); // should at least work
    }

    
    public static Object[][] dropReturnCases() {
        return new Object[][]{
            { boolean.class, true         },
            { byte.class,    (byte) 10    },
            { char.class,    'x'          },
            { short.class,   (short) 10   },
            { int.class,     10           },
            { long.class,    10L          },
            { float.class,   10F          },
            { double.class,  10D          },
            { Object.class,  new Object() },
            { String.class,  "ABCD"       },
        };
    }
}
