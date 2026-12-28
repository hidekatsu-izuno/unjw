/*
 * Copyright (c) 2023, Oracle and/or its affiliates. All rights reserved.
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
package common.catalog;

/**
 * @test @bug 8306055
 * @library /javax/xml/jaxp/libs /javax/xml/jaxp/unittest
 * @modules java.xml/jdk.xml.internal
 * @run driver common.catalog.StAXTest 0 // verifies default setting catalog.resolve=allow
 * @run driver common.catalog.StAXTest 1 // verifies overriding with catalog.resolve=strict in a config file
 * @run driver common.catalog.StAXTest 2 // verifies overriding with system property
 * @run driver common.catalog.StAXTest 3 // verifies overriding with factory setting (catalog.resolve=strict)
 * @run driver common.catalog.StAXTest 4 // verifies external DTD resolution with the JDK Catalog while resolve=strict in config file
 * @run driver common.catalog.StAXTest 5 // verifies external DTD resolution with the JDK Catalog while resolve=strict in API setting
 * @run driver common.catalog.StAXTest 6 // verifies external DTD resolution with a custom Catalog while resolve=strict in config file
 * @run driver common.catalog.StAXTest 7 // verifies external DTD resolution with a custom Catalog while resolve=strict in API setting
 * @run driver common.catalog.StAXTest 8 // verifies external parameter are resolved with a custom Catalog though resolve=strict in API setting
 * @run driver common.catalog.StAXTest 9 // verifies XInclude are resolved with a custom Catalog though resolve=strict in API setting
 * @summary verifies DOM's support of the JDK Catalog.
 */
public class StAXTest extends CatalogTestBase {
    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 0 // verifies default setting catalog.resolve=allow")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {"0", "//", "verifies", "default", "setting", "catalog.resolve=allow"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 1 // verifies overriding with catalog.resolve=strict in a config file")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"1", "//", "verifies", "overriding", "with", "catalog.resolve=strict", "in", "a", "config", "file"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 2 // verifies overriding with system property")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"2", "//", "verifies", "overriding", "with", "system", "property"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 3 // verifies overriding with factory setting (catalog.resolve=strict)")
    @org.junit.jupiter.api.Test
    void regression4() throws Throwable {
        String[] args = {"3", "//", "verifies", "overriding", "with", "factory", "setting", "(catalog.resolve=strict)"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 4 // verifies external DTD resolution with the JDK Catalog while resolve=strict in config file")
    @org.junit.jupiter.api.Test
    void regression5() throws Throwable {
        String[] args = {"4", "//", "verifies", "external", "DTD", "resolution", "with", "the", "JDK", "Catalog", "while", "resolve=strict", "in", "config", "file"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 5 // verifies external DTD resolution with the JDK Catalog while resolve=strict in API setting")
    @org.junit.jupiter.api.Test
    void regression6() throws Throwable {
        String[] args = {"5", "//", "verifies", "external", "DTD", "resolution", "with", "the", "JDK", "Catalog", "while", "resolve=strict", "in", "API", "setting"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 6 // verifies external DTD resolution with a custom Catalog while resolve=strict in config file")
    @org.junit.jupiter.api.Test
    void regression7() throws Throwable {
        String[] args = {"6", "//", "verifies", "external", "DTD", "resolution", "with", "a", "custom", "Catalog", "while", "resolve=strict", "in", "config", "file"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 7 // verifies external DTD resolution with a custom Catalog while resolve=strict in API setting")
    @org.junit.jupiter.api.Test
    void regression8() throws Throwable {
        String[] args = {"7", "//", "verifies", "external", "DTD", "resolution", "with", "a", "custom", "Catalog", "while", "resolve=strict", "in", "API", "setting"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 8 // verifies external parameter are resolved with a custom Catalog though resolve=strict in API setting")
    @org.junit.jupiter.api.Test
    void regression9() throws Throwable {
        String[] args = {"8", "//", "verifies", "external", "parameter", "are", "resolved", "with", "a", "custom", "Catalog", "though", "resolve=strict", "in", "API", "setting"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.catalog.StAXTest 9 // verifies XInclude are resolved with a custom Catalog though resolve=strict in API setting")
    @org.junit.jupiter.api.Test
    void regression10() throws Throwable {
        String[] args = {"9", "//", "verifies", "XInclude", "are", "resolved", "with", "a", "custom", "Catalog", "though", "resolve=strict", "in", "API", "setting"};
        new StAXTest().run(args[0]);
    }

    public void run(String index) throws Exception {
        paramMap(Processor.STAX, null, index);
        super.testStAX(filename, fsp, state, config, sysProp, apiProp, cc, expectError, error);

    }
}
