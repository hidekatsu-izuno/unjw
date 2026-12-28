/*
 * Copyright (c) 2015, 2024, Oracle and/or its affiliates. All rights reserved.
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

package xpath;

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.io.File;

import javax.xml.xpath.XPath;
import javax.xml.xpath.XPathExpression;
import javax.xml.xpath.XPathExpressionException;
import javax.xml.xpath.XPathNodes;
import javax.xml.xpath.XPathEvaluationResult;



import org.w3c.dom.Document;
import org.w3c.dom.Node;

/*
 * @test
 * @bug 8054196
 * @library /javax/xml/jaxp/libs /javax/xml/jaxp/unittest
 * @run testng/othervm xpath.XPathExpAnyTypeTest
 * @summary Test for the project XPath: support any type. This test covers the new
 * evaluateExpression methods of XPathExpression.
 */
public class XPathExpAnyTypeTest extends XPathTestBase {

    /*
     * Check that NPE is thrown when the class type is null.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("xpath")
    public void test02(XPath xpath) throws XPathExpressionException {
        Assertions.assertThrows(NullPointerException.class, () -> {
            XPathExpression exp = xpath.compile("1+1");
            double result = exp.evaluateExpression((Object)null, null);
        });
    }

    /*
     * Parameter item can be null when the expression does not depends on the
     * context.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("xpath")
    public void test03(XPath xpath) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("1+1");
        int result = exp.evaluateExpression((Object)null, Integer.class);
        Assertions.assertTrue(result == 2);
    }

    /*
     * Test return type: boolean.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test04(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("boolean(/Customers/Customer[@id=\"x3\"])");
        boolean result1 = exp.evaluateExpression(doc, Boolean.class);
        Assertions.assertTrue(result1);
    }

    /*
     * Test return type: numeric.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test05(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("count(/Customers/Customer)");
        double result1 = exp.evaluateExpression(doc, Double.class);
        Assertions.assertTrue(result1 == 3.0);

        int result2 = exp.evaluateExpression(doc, Integer.class);
        Assertions.assertTrue(result2 == 3);
    }

    /*
     * Test return type: String.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test06(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("string(/Customers/Customer[@id=\"x3\"]/Phone/text())");
        String result1 = exp.evaluateExpression(doc, String.class);
        Assertions.assertTrue(result1.equals("3333333333"));
    }

    /*
     * Test return type: NodeSet.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test07(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("/Customers/Customer");
        XPathNodes nodes = exp.evaluateExpression(doc, XPathNodes.class);
        Assertions.assertTrue(nodes.size() == 3);
        for (Node n : nodes) {
            ValueAssertions.assertValueEquals(n.getLocalName(), "Customer");
        }
    }

    /*
     * Test return type: Node.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test08(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("/Customers/Customer[@id=\"x3\"]");
        Node n = exp.evaluateExpression(doc, Node.class);
        ValueAssertions.assertValueEquals(n.getLocalName(), "Customer");
    }

    /*
     * Test return type: Unsupported type.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test09(XPath xpath, Document doc) throws XPathExpressionException {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            XPathExpression exp = xpath.compile("/Customers/Customer[@id=\"x3\"]");
            File n = exp.evaluateExpression(doc, File.class);
        });
    }

    /*
     * Test return type: Any::Boolean.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test10(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("boolean(/Customers/Customer[@id=\"x3\"])");
        XPathEvaluationResult<?> result = exp.evaluateExpression(doc);
        verifyResult(result, true);
    }

    /*
     * Test return type: Any::Number.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test11(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("count(/Customers/Customer)");
        XPathEvaluationResult<?> result = exp.evaluateExpression(doc);
        verifyResult(result, 3.0);
    }

    /*
     * Test return type: Any::String.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test12(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("string(/Customers/Customer[@id=\"x3\"]/Phone/text())");
        XPathEvaluationResult<?> result = exp.evaluateExpression(doc, XPathEvaluationResult.class);
        verifyResult(result, "3333333333");
    }

    /*
     * Test return type: Any::Nodeset.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test13(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("/Customers/Customer");
        XPathEvaluationResult<?> result = exp.evaluateExpression(doc);
        verifyResult(result, "Customer");
    }

    /*
     * Test return type: Any::Node.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test14(XPath xpath, Document doc) throws XPathExpressionException {
        XPathExpression exp = xpath.compile("/Customers/Customer[@id=\"x3\"]");
        XPathEvaluationResult<?> result = exp.evaluateExpression(doc);
        verifyResult(result, "Customer");
    }

}
