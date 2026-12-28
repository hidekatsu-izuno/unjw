/*
 * Copyright (c) 2023, Oracle and/or its affiliates. All rights reserved.
 * ORACLE PROPRIETARY/CONFIDENTIAL. Use is subject to license terms.
 */
package common.dtd;

import common.util.TestBase;

/**
 * @test @bug 8306632
 * @library /javax/xml/jaxp/libs /javax/xml/jaxp/unittest
 * @modules java.xml/jdk.xml.internal
 * @run driver common.dtd.StAXTest 0 // verifies default setting dtd.support=allow
 * @run driver common.dtd.StAXTest 1 // verifies overriding with config file
 * @run driver common.dtd.StAXTest 2 // verifies overriding with system property
 * @run driver common.dtd.StAXTest 3 // verifies overriding with factory setting (DTD=deny)
 * @run driver common.dtd.StAXTest 4 // verifies DTD=ignore
 * @run driver common.dtd.StAXTest 5 // verifies disallow-doctype-decl=false
 * @run driver common.dtd.StAXTest 6 // verifies disallow-doctype-decl=true
 * @run driver common.dtd.StAXTest 7 // verifies supportDTD=true
 * @run driver common.dtd.StAXTest 8 // verifies supportDTD=false
 * @summary verifies StAX's support of the property jdk.xml.dtd.support.
 */
public class StAXTest extends DTDTestBase {

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 0 // verifies default setting dtd.support=allow")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {"0", "//", "verifies", "default", "setting", "dtd.support=allow"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 1 // verifies overriding with config file")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"1", "//", "verifies", "overriding", "with", "config", "file"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 2 // verifies overriding with system property")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"2", "//", "verifies", "overriding", "with", "system", "property"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 3 // verifies overriding with factory setting (DTD=deny)")
    @org.junit.jupiter.api.Test
    void regression4() throws Throwable {
        String[] args = {"3", "//", "verifies", "overriding", "with", "factory", "setting", "(DTD=deny)"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 4 // verifies DTD=ignore")
    @org.junit.jupiter.api.Test
    void regression5() throws Throwable {
        String[] args = {"4", "//", "verifies", "DTD=ignore"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 5 // verifies disallow-doctype-decl=false")
    @org.junit.jupiter.api.Test
    void regression6() throws Throwable {
        String[] args = {"5", "//", "verifies", "disallow-doctype-decl=false"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 6 // verifies disallow-doctype-decl=true")
    @org.junit.jupiter.api.Test
    void regression7() throws Throwable {
        String[] args = {"6", "//", "verifies", "disallow-doctype-decl=true"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 7 // verifies supportDTD=true")
    @org.junit.jupiter.api.Test
    void regression8() throws Throwable {
        String[] args = {"7", "//", "verifies", "supportDTD=true"};
        new StAXTest().run(args[0]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.StAXTest 8 // verifies supportDTD=false")
    @org.junit.jupiter.api.Test
    void regression9() throws Throwable {
        String[] args = {"8", "//", "verifies", "supportDTD=false"};
        new StAXTest().run(args[0]);
    }

    public void run(String index) throws Exception {
        paramMap(TestBase.Processor.STAX, null, index);
        super.testStAX(filename, fsp, state, config, sysProp, apiProp, expectError, error);
    }
}
