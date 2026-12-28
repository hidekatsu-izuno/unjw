/*
 * Copyright (c) 2008, 2018, Oracle and/or its affiliates. All rights reserved.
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
 * @bug 6706974 8014628 8194486
 * @summary Add krb5 test infrastructure
 * @library /test/lib
 * @compile -XDignore.symbol.file BasicKrb5Test.java
 * @run main jdk.test.lib.FileInstaller TestHosts TestHosts
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des3-cbc-sha1
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5 -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   des3-cbc-sha1 -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1 -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1 -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2 -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2 -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac -s
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5 -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   des3-cbc-sha1 -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1 -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1 -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2 -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2 -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   des-cbc-crc -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   des-cbc-md5 -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   des3-cbc-sha1 -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   aes128-sha1 -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   aes256-sha1 -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   aes128-sha2 -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   aes256-sha2 -s -C
 * @run main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test
 *                   rc4-hmac -s -C
 */

import org.ietf.jgss.GSSName;
import sun.security.jgss.GSSUtil;
import sun.security.krb5.KrbException;

/**
 * Basic JGSS/krb5 test with 3 parties: client, server, backend server. Each
 * party uses JAAS login to get subjects and executes JGSS calls using
 * Subject.doAs.
 */
public class BasicKrb5Test {

    private static boolean conf = true;
    /**
     * @param args empty or etype
     */
    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test")
    @org.junit.jupiter.api.Test
    void regression1() throws Throwable {
        String[] args = {};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc")
    @org.junit.jupiter.api.Test
    void regression2() throws Throwable {
        String[] args = {"des-cbc-crc"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5")
    @org.junit.jupiter.api.Test
    void regression3() throws Throwable {
        String[] args = {"des-cbc-md5"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des3-cbc-sha1")
    @org.junit.jupiter.api.Test
    void regression4() throws Throwable {
        String[] args = {"des3-cbc-sha1"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1")
    @org.junit.jupiter.api.Test
    void regression5() throws Throwable {
        String[] args = {"aes128-sha1"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1")
    @org.junit.jupiter.api.Test
    void regression6() throws Throwable {
        String[] args = {"aes256-sha1"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2")
    @org.junit.jupiter.api.Test
    void regression7() throws Throwable {
        String[] args = {"aes128-sha2"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2")
    @org.junit.jupiter.api.Test
    void regression8() throws Throwable {
        String[] args = {"aes256-sha2"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac")
    @org.junit.jupiter.api.Test
    void regression9() throws Throwable {
        String[] args = {"rc4-hmac"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test -s")
    @org.junit.jupiter.api.Test
    void regression10() throws Throwable {
        String[] args = {"-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc -s")
    @org.junit.jupiter.api.Test
    void regression11() throws Throwable {
        String[] args = {"des-cbc-crc", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5 -s")
    @org.junit.jupiter.api.Test
    void regression12() throws Throwable {
        String[] args = {"des-cbc-md5", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des3-cbc-sha1 -s")
    @org.junit.jupiter.api.Test
    void regression13() throws Throwable {
        String[] args = {"des3-cbc-sha1", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1 -s")
    @org.junit.jupiter.api.Test
    void regression14() throws Throwable {
        String[] args = {"aes128-sha1", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1 -s")
    @org.junit.jupiter.api.Test
    void regression15() throws Throwable {
        String[] args = {"aes256-sha1", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2 -s")
    @org.junit.jupiter.api.Test
    void regression16() throws Throwable {
        String[] args = {"aes128-sha2", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2 -s")
    @org.junit.jupiter.api.Test
    void regression17() throws Throwable {
        String[] args = {"aes256-sha2", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac -s")
    @org.junit.jupiter.api.Test
    void regression18() throws Throwable {
        String[] args = {"rc4-hmac", "-s"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test -C")
    @org.junit.jupiter.api.Test
    void regression19() throws Throwable {
        String[] args = {"-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc -C")
    @org.junit.jupiter.api.Test
    void regression20() throws Throwable {
        String[] args = {"des-cbc-crc", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5 -C")
    @org.junit.jupiter.api.Test
    void regression21() throws Throwable {
        String[] args = {"des-cbc-md5", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des3-cbc-sha1 -C")
    @org.junit.jupiter.api.Test
    void regression22() throws Throwable {
        String[] args = {"des3-cbc-sha1", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1 -C")
    @org.junit.jupiter.api.Test
    void regression23() throws Throwable {
        String[] args = {"aes128-sha1", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1 -C")
    @org.junit.jupiter.api.Test
    void regression24() throws Throwable {
        String[] args = {"aes256-sha1", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2 -C")
    @org.junit.jupiter.api.Test
    void regression25() throws Throwable {
        String[] args = {"aes128-sha2", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2 -C")
    @org.junit.jupiter.api.Test
    void regression26() throws Throwable {
        String[] args = {"aes256-sha2", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac -C")
    @org.junit.jupiter.api.Test
    void regression27() throws Throwable {
        String[] args = {"rc4-hmac", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test -s -C")
    @org.junit.jupiter.api.Test
    void regression28() throws Throwable {
        String[] args = {"-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-crc -s -C")
    @org.junit.jupiter.api.Test
    void regression29() throws Throwable {
        String[] args = {"des-cbc-crc", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des-cbc-md5 -s -C")
    @org.junit.jupiter.api.Test
    void regression30() throws Throwable {
        String[] args = {"des-cbc-md5", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test des3-cbc-sha1 -s -C")
    @org.junit.jupiter.api.Test
    void regression31() throws Throwable {
        String[] args = {"des3-cbc-sha1", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha1 -s -C")
    @org.junit.jupiter.api.Test
    void regression32() throws Throwable {
        String[] args = {"aes128-sha1", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha1 -s -C")
    @org.junit.jupiter.api.Test
    void regression33() throws Throwable {
        String[] args = {"aes256-sha1", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes128-sha2 -s -C")
    @org.junit.jupiter.api.Test
    void regression34() throws Throwable {
        String[] args = {"aes128-sha2", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test aes256-sha2 -s -C")
    @org.junit.jupiter.api.Test
    void regression35() throws Throwable {
        String[] args = {"aes256-sha2", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    @org.junit.jupiter.api.DisplayName("main/othervm -Djdk.net.hosts.file=TestHosts BasicKrb5Test rc4-hmac -s -C")
    @org.junit.jupiter.api.Test
    void regression36() throws Throwable {
        String[] args = {"rc4-hmac", "-s", "-C"};

        String etype = null;
        for (String arg: args) {
            if (arg.equals("-s")) Context.usingStream = true;
            else if (arg.equals("-C")) conf = false;
            else etype = arg;
        }

        // Creates and starts the KDC. This line must be put ahead of etype check
        // since the check needs a krb5.conf.
        try {
            new OneKDC(etype).writeJAASConf();
        } catch (KrbException ke) {
            System.out.println("Testing etype " + etype + "Not supported.");
            return;
        }

        new BasicKrb5Test().go(OneKDC.SERVER, OneKDC.BACKEND);
    }

    void go(final String server, final String backend) throws Exception {
        Context c, s, s2, b;
        c = Context.fromJAAS("client");
        s = Context.fromJAAS("server");
        b = Context.fromJAAS("backend");

        c.startAsClient(server, GSSUtil.GSS_KRB5_MECH_OID);
        c.x().requestCredDeleg(true);
        c.x().requestConf(conf);
        s.startAsServer(GSSUtil.GSS_KRB5_MECH_OID);

        c.status();
        s.status();

        Context.handshake(c, s);
        GSSName client = c.x().getSrcName();

        c.status();
        s.status();

        Context.transmit("i say high --", c, s);
        Context.transmit("   you say low", s, c);

        s2 = s.delegated();
        s.dispose();
        s = null;

        s2.startAsClient(backend, GSSUtil.GSS_KRB5_MECH_OID);
        s2.x().requestConf(conf);
        b.startAsServer(GSSUtil.GSS_KRB5_MECH_OID);

        s2.status();
        b.status();

        Context.handshake(s2, b);
        GSSName client2 = b.x().getSrcName();

        if (!client.equals(client2)) {
            throw new Exception("Delegation failed");
        }

        s2.status();
        b.status();

        Context.transmit("you say hello --", s2, b);
        Context.transmit("   i say goodbye", b, s2);

        s2.dispose();
        b.dispose();
    }
}
