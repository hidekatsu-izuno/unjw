/*
 * Copyright (c) 2012, Oracle and/or its affiliates. All rights reserved.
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
 * test
 * @bug 6282388
 * @summary Tests that AWT use correct toolkit to be wrapped into HeadlessToolkit
 * @author artem.ananiev@sun.com: area=awt.headless
 * @run shell WrappedToolkitTest.sh
 */

import java.awt.*;

import java.lang.reflect.*;

import sun.awt.*;

public class TestWrapped
{
    @org.junit.jupiter.api.DisplayName("main TestWrapped sun.awt.windows.WToolkit")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {"sun.awt.windows.WToolkit"};
        try
        {
        if (args.length != 1) {
            System.err.println("No correct toolkit class name is specified, test is not run");
            { org.junit.jupiter.api.Assertions.assertEquals(0, 0); return; }
        }

        String correctToolkitClassName = args[0];
        Toolkit tk = Toolkit.getDefaultToolkit();
        Class tkClass = tk.getClass();
        if (!tkClass.getName().equals("sun.awt.HeadlessToolkit"))
        {
            System.err.println(tkClass.getName());
            System.err.println("Error: default toolkit is not an instance of HeadlessToolkit");
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }

        Field f = tkClass.getDeclaredField("tk");
        f.setAccessible(true);
        Class wrappedClass = f.get(tk).getClass();
        if (!wrappedClass.getName().equals(correctToolkitClassName)) {
            System.err.println(wrappedClass.getName());
            System.err.println("Error: wrapped toolkit is not an instance of " + correctToolkitClassName);
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }
        }
        catch (Exception z)
        {
            z.printStackTrace(System.err);
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }

        { org.junit.jupiter.api.Assertions.assertEquals(0, 0); return; }
    }

    @org.junit.jupiter.api.DisplayName("main TestWrapped sun.awt.X11.XToolkit")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"sun.awt.X11.XToolkit"};
        try
        {
        if (args.length != 1) {
            System.err.println("No correct toolkit class name is specified, test is not run");
            { org.junit.jupiter.api.Assertions.assertEquals(0, 0); return; }
        }

        String correctToolkitClassName = args[0];
        Toolkit tk = Toolkit.getDefaultToolkit();
        Class tkClass = tk.getClass();
        if (!tkClass.getName().equals("sun.awt.HeadlessToolkit"))
        {
            System.err.println(tkClass.getName());
            System.err.println("Error: default toolkit is not an instance of HeadlessToolkit");
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }

        Field f = tkClass.getDeclaredField("tk");
        f.setAccessible(true);
        Class wrappedClass = f.get(tk).getClass();
        if (!wrappedClass.getName().equals(correctToolkitClassName)) {
            System.err.println(wrappedClass.getName());
            System.err.println("Error: wrapped toolkit is not an instance of " + correctToolkitClassName);
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }
        }
        catch (Exception z)
        {
            z.printStackTrace(System.err);
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }

        { org.junit.jupiter.api.Assertions.assertEquals(0, 0); return; }
    }

    @org.junit.jupiter.api.DisplayName("main TestWrapped sun.lwawt.macosx.LWCToolkit")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"sun.lwawt.macosx.LWCToolkit"};
        try
        {
        if (args.length != 1) {
            System.err.println("No correct toolkit class name is specified, test is not run");
            { org.junit.jupiter.api.Assertions.assertEquals(0, 0); return; }
        }

        String correctToolkitClassName = args[0];
        Toolkit tk = Toolkit.getDefaultToolkit();
        Class tkClass = tk.getClass();
        if (!tkClass.getName().equals("sun.awt.HeadlessToolkit"))
        {
            System.err.println(tkClass.getName());
            System.err.println("Error: default toolkit is not an instance of HeadlessToolkit");
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }

        Field f = tkClass.getDeclaredField("tk");
        f.setAccessible(true);
        Class wrappedClass = f.get(tk).getClass();
        if (!wrappedClass.getName().equals(correctToolkitClassName)) {
            System.err.println(wrappedClass.getName());
            System.err.println("Error: wrapped toolkit is not an instance of " + correctToolkitClassName);
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }
        }
        catch (Exception z)
        {
            z.printStackTrace(System.err);
            { org.junit.jupiter.api.Assertions.assertEquals(0, -1); return; }
        }

        { org.junit.jupiter.api.Assertions.assertEquals(0, 0); return; }
    }
}
