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
import javax.xml.xpath.XPathNodes;
import javax.xml.xpath.XPathEvaluationResult;
import javax.xml.xpath.XPathExpressionException;



import org.w3c.dom.Document;
import org.w3c.dom.Node;

/*
 * @test
 * @bug 8054196
 * @library /javax/xml/jaxp/libs /javax/xml/jaxp/unittest
 * @run testng/othervm xpath.XPathAnyTypeTest
 * @summary Test for the project XPath: support any type. This test covers the new
 * evaluateExpression methods of XPath, as well as XPathNodes and XPathEvaluationResult.
 */
public class XPathAnyTypeTest extends XPathTestBase {
    /*
     Test for resolveFunction(QName functionName,int arity); evaluate throws
     NPE if functionName  is null.
     */

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("xpath")
    public void testCheckXPathFunctionResolver02(XPath xpath) throws XPathExpressionException {
        Assertions.assertThrows(NullPointerException.class, () -> {
            xpath.setXPathFunctionResolver((functionName, arity) -> null);
            ValueAssertions.assertValueEquals(xpath.evaluate(null, "5"), "2");
        });
    }
    /*
     Check that NPE is thrown when expression is null.
     */

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("xpath")
    public void test01(XPath xpath) throws XPathExpressionException {
        Assertions.assertThrows(NullPointerException.class, () -> {
            double result = xpath.evaluateExpression(null, (Object) null, Double.class);
        });
    }

    /*
     Check that NPE is thrown when the class type is null.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("xpath")
    public void test02(XPath xpath) throws XPathExpressionException {
        Assertions.assertThrows(NullPointerException.class, () -> {
            double result = xpath.evaluateExpression("1+1", (Object) null, null);
        });
    }

    /*
     Parameter item can be null when the expression does not depends on the
     context.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("xpath")
    public void test03(XPath xpath) throws XPathExpressionException {
        int result = xpath.evaluateExpression("1+1", (Object) null, Integer.class);
        Assertions.assertTrue(result == 2);
    }

    /*
     * Test return type: boolean.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test04(XPath xpath, Document doc) throws XPathExpressionException {
        boolean result1 = xpath.evaluateExpression("boolean" +
                "(/Customers/Customer[@id=\"x3\"])", doc, Boolean.class);
        Assertions.assertTrue(result1);
    }

    /*
     * Test return type: numeric. Subtypes supported: Double, Integer and Long
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test05(XPath xpath, Document doc) throws XPathExpressionException {
        double result1 = xpath.evaluateExpression("count(/Customers/Customer)", doc, Double.class);
        Assertions.assertTrue(result1 == 3.0);
        int result2 = xpath.evaluateExpression("count(/Customers/Customer)", doc, Integer.class);
        Assertions.assertTrue(result2 == 3);
        long result3 = xpath.evaluateExpression("count(/Customers/Customer)", doc, Long.class);
        Assertions.assertTrue(result3 == 3);
    }

    /*
     * Test return type: numeric.  Of the subtypes of Number, only Double,
     * Integer and Long are required.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("invalidNumericTypes")
    public void test06(XPath xpath, Class<Number> type) throws XPathExpressionException {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            xpath.evaluateExpression("1+1", (Object) null, type);
        });
    }

    /*
     * Test return type: String.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test07(XPath xpath, Document doc) throws XPathExpressionException {
        String result1 = xpath.evaluateExpression("string(/Customers/Customer" +
                "[@id=\"x3\"]/Phone/text())", doc, String.class);
        Assertions.assertTrue(result1.equals("3333333333"));
    }

    /*
     * Test return type: NodeSet.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test08(XPath xpath, Document doc) throws XPathExpressionException {
        XPathNodes nodes = xpath.evaluateExpression("/Customers/Customer", doc, XPathNodes.class);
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
    public void test09(XPath xpath, Document doc) throws XPathExpressionException {
        Node n = xpath.evaluateExpression("/Customers/Customer[@id=\"x3\"]",
                doc, Node.class);
        ValueAssertions.assertValueEquals(n.getLocalName(), "Customer");
    }

    /*
     * Test return type: Unsupported type.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test10(XPath xpath, Document doc) throws XPathExpressionException {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            File n = xpath.evaluateExpression("/Customers/Customer[@id=\"x3\"]",
                    doc, File.class);
        });
    }

    /*
     * Test return type: Any::Boolean.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test11(XPath xpath, Document doc) throws XPathExpressionException {
        XPathEvaluationResult<?> result = xpath.evaluateExpression(
                "boolean(/Customers/Customer[@id=\"x3\"])", doc);
        verifyResult(result, true);
    }

    /*
     * Test return type: Any::Number.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test12(XPath xpath, Document doc) throws XPathExpressionException {
        XPathEvaluationResult<?> result = xpath.evaluateExpression("count(/Customers/Customer)", doc);
        verifyResult(result, 3.0);
    }

    /*
     * Test return type: Any::String.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test13(XPath xpath, Document doc) throws XPathExpressionException {
        XPathEvaluationResult<?> result = xpath.evaluateExpression(
                "string(/Customers/Customer[@id=\"x3\"]/Phone/text())", doc, XPathEvaluationResult.class);
        verifyResult(result, "3333333333");
    }

    /*
     * Test return type: Any::Nodeset.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test14(XPath xpath, Document doc) throws XPathExpressionException {
        XPathEvaluationResult<?> result = xpath.evaluateExpression("/Customers/Customer", doc);
        verifyResult(result, "Customer");
    }

    /*
     * Test return type: Any::Node.
     */
    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("document")
    public void test15(XPath xpath, Document doc) throws XPathExpressionException {
        XPathEvaluationResult<?> result = xpath.evaluateExpression(
                "/Customers/Customer[@id=\"x3\"]", doc);
        verifyResult(result, "Customer");
    }
}
