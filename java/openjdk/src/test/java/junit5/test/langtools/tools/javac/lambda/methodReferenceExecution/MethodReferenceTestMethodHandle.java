/*
 * Copyright (c) 2013, Oracle and/or its affiliates. All rights reserved.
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

/**
 * @test
 * @bug 8028739
 * @summary javac generates incorrect descriptor for MethodHandle::invoke
 * @run testng MethodReferenceTestMethodHandle
 */

import java.lang.invoke.*;
import java.util.*;


import static org.junit.jupiter.api.Assertions.assertEquals;


public class MethodReferenceTestMethodHandle {

  MethodHandles.Lookup lookup = MethodHandles.lookup();

  interface ReplaceItf {
      Object apply(String a, char b, char c) throws Throwable;
  }

  interface FormatItf {
      Object apply(String a, Object... args) throws Throwable;
  }

  interface AddItf {
      void apply(List st, int idx, Object v) throws Throwable;
  }

  @org.junit.jupiter.api.Test
    public void testVirtual() throws Throwable {

      MethodType mt = MethodType.methodType(String.class, char.class, char.class);
      MethodHandle ms = lookup.findVirtual(String.class, "replace", mt);

      // --- String.replace(String, char, char) ---

      assertEquals(ms.invoke("some string to search", 's', 'o'), "oome otring to oearch");

      ReplaceItf f1 = (a, b, c) -> ms.invoke(a,b,c);
      assertEquals(f1.apply("some string to search", 's', 'o'), "oome otring to oearch");

      ReplaceItf f2 = ms::invoke;
      assertEquals(f2.apply("some string to search", 's', 'o'), "oome otring to oearch");
      assertEquals(f2.apply("some string to search", new Character('s'), 'o'), "oome otring to oearch");
      assertEquals(((ReplaceItf) ms::invoke).apply("some string to search", 's', 'o'), "oome otring to oearch");
  }

  @org.junit.jupiter.api.Test
    public void testStatic() throws Throwable {
      MethodType fmt = MethodType.methodType(String.class, String.class, (new Object[1]).getClass());
      MethodHandle fms = lookup.findStatic(String.class, "format", fmt);

      // --- String.format(String, Object...) ---

      assertEquals(fms.invoke("Testing %s %d %x", "One", new Integer(2), 3), "Testing One 2 3");

      FormatItf ff2 = fms::invoke;
      assertEquals(ff2.apply("Testing %s %d %x", "One", new Integer(2), 3), "Testing One 2 3");
      assertEquals(((FormatItf) fms::invoke).apply("Testing %s %d %x", "One", new Integer(2), 3), "Testing One 2 3");
      assertEquals(ff2.apply("Testing %s %d %x %s", "One", new Integer(2), 3, "four"), "Testing One 2 3 four");
  }

  @org.junit.jupiter.api.Test
    public void testVoid() throws Throwable {
      MethodType pmt = MethodType.methodType(void.class, int.class, Object.class);
      MethodHandle pms = lookup.findVirtual(List.class, "add", pmt);
      List<String> list = new ArrayList<>();

      // --- List.add(int,String) ---

      pms.invoke(list, 0, "Hi");

      AddItf pf2 = pms::invoke;
      pf2.apply(list, 1, "there");
      AddItf pf3 = pms::invokeExact;
      pf3.apply(list, 2, "you");
      assertEquals(list.get(0), "Hi");
      assertEquals(list.get(1), "there");
      assertEquals(list.get(2), "you");
   }
}
