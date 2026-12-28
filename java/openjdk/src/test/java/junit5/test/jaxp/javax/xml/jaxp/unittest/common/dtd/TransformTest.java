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
 * @run driver common.dtd.TransformTest Stylesheet 0 // verifies default setting dtd.support=allow
 * @run driver common.dtd.TransformTest Stylesheet 1 // verifies overriding with config file
 * @run driver common.dtd.TransformTest Stylesheet 2 // verifies overriding with system property
 * @run driver common.dtd.TransformTest Stylesheet 3 // verifies overriding with factory setting (DTD=deny)
 * @run driver common.dtd.TransformTest Stylesheet 4 // verifies DTD=ignore
 * @run driver common.dtd.TransformTest Transform 0 // verifies default setting dtd.support=allow
 * @run driver common.dtd.TransformTest Transform 1 // verifies overriding with config file
 * @run driver common.dtd.TransformTest Transform 2 // verifies overriding with system property
 * @run driver common.dtd.TransformTest Transform 3 // verifies overriding with factory setting (DTD=deny)
 * @run driver common.dtd.TransformTest Transform 4 // verifies DTD=ignore
 * @summary verifies Transform's support of the property jdk.xml.dtd.support.
 */
public class TransformTest extends DTDTestBase {

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Stylesheet 0 // verifies default setting dtd.support=allow")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {"Stylesheet", "0", "//", "verifies", "default", "setting", "dtd.support=allow"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Stylesheet 1 // verifies overriding with config file")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"Stylesheet", "1", "//", "verifies", "overriding", "with", "config", "file"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Stylesheet 2 // verifies overriding with system property")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"Stylesheet", "2", "//", "verifies", "overriding", "with", "system", "property"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Stylesheet 3 // verifies overriding with factory setting (DTD=deny)")
    @org.junit.jupiter.api.Test
    void regression4() throws Throwable {
        String[] args = {"Stylesheet", "3", "//", "verifies", "overriding", "with", "factory", "setting", "(DTD=deny)"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Stylesheet 4 // verifies DTD=ignore")
    @org.junit.jupiter.api.Test
    void regression5() throws Throwable {
        String[] args = {"Stylesheet", "4", "//", "verifies", "DTD=ignore"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Transform 0 // verifies default setting dtd.support=allow")
    @org.junit.jupiter.api.Test
    void regression6() throws Throwable {
        String[] args = {"Transform", "0", "//", "verifies", "default", "setting", "dtd.support=allow"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Transform 1 // verifies overriding with config file")
    @org.junit.jupiter.api.Test
    void regression7() throws Throwable {
        String[] args = {"Transform", "1", "//", "verifies", "overriding", "with", "config", "file"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Transform 2 // verifies overriding with system property")
    @org.junit.jupiter.api.Test
    void regression8() throws Throwable {
        String[] args = {"Transform", "2", "//", "verifies", "overriding", "with", "system", "property"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Transform 3 // verifies overriding with factory setting (DTD=deny)")
    @org.junit.jupiter.api.Test
    void regression9() throws Throwable {
        String[] args = {"Transform", "3", "//", "verifies", "overriding", "with", "factory", "setting", "(DTD=deny)"};
        new TransformTest().run(args[0], args[1]);
    }

    @org.junit.jupiter.api.DisplayName("driver common.dtd.TransformTest Transform 4 // verifies DTD=ignore")
    @org.junit.jupiter.api.Test
    void regression10() throws Throwable {
        String[] args = {"Transform", "4", "//", "verifies", "DTD=ignore"};
        new TransformTest().run(args[0], args[1]);
    }

    public void run(String method, String index) throws Exception {
        paramMap(TestBase.Processor.TRANSFORMER, method, index);
        switch (method) {
            case "Stylesheet":
                super.testStylesheet(filename, xsl, fsp, state, config, sysProp, apiProp, expectError, error);
                break;
            case "Transform":
                super.testTransform(filename, xsl, fsp, state, config, sysProp, apiProp, expectError, error);
                break;
        }
    }
}
