//
// Copyright (c) 2004, 2018, Oracle and/or its affiliates. All rights reserved.
// DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
//
// This code is free software; you can redistribute it and/or modify it
// under the terms of the GNU General Public License version 2 only, as
// published by the Free Software Foundation.
//
// This code is distributed in the hope that it will be useful, but WITHOUT
// ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
// version 2 for more details (a copy is included in the LICENSE file that
// accompanied this code).
//
// You should have received a copy of the GNU General Public License version
// 2 along with this work; if not, write to the Free Software Foundation,
// Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
//
// Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
// or visit www.oracle.com if you need additional information or have any
// questions.
//
//

import static org.junit.jupiter.api.Assertions.*;

@org.junit.jupiter.api.condition.EnabledIfSystemProperty(
        named = "unjw.reference", matches = "true",
        disabledReason = "Requires jstat and HotSpot performance counters")
class jstatHelpTest extends openjdk.JstatCase {
    @org.junit.jupiter.api.Test
    void output() throws Exception {
        assertEquals("Usage:jstat--help|-optionsjstat-<option>[-t][-h<lines>]<vmid>[<interval>[<count>]]Definitions:<option>Anoptionreportedbythe-optionsoption<vmid>VirtualMachineIdentifier.Avmidtakesthefollowingform:<lvmid>[@<hostname>[:<port>]]Where<lvmid>isthelocalvmidentifierforthetargetJavavirtualmachine,typicallyaprocessid;<hostname>isthenameofthehostrunningthetargetJavavirtualmachine;and<port>istheportnumberforthermiregistryonthetargethost.SeethejvmstatdocumentationforamorecompletedescriptionoftheVirtualMachineIdentifier.<lines>Numberofsamplesbetweenheaderlines.<interval>Samplinginterval.Thefollowingformsareallowed:<n>[\"ms\"|\"s\"]Where<n>isanintegerandthesuffixspecifiestheunitsasmilliseconds(\"ms\")orseconds(\"s\").Thedefaultunitsare\"ms\".<count>Numberofsamplestotakebeforeterminating.-J<flag>Pass<flag>directlytotheruntimesystem.-?-h--helpPrintsthishelpmessage.-helpPrintsthishelpmessage.", String.join("", jstat("-?")).replaceAll("\\s+", ""));
        assertEquals("Usage:jstat--help|-optionsjstat-<option>[-t][-h<lines>]<vmid>[<interval>[<count>]]Definitions:<option>Anoptionreportedbythe-optionsoption<vmid>VirtualMachineIdentifier.Avmidtakesthefollowingform:<lvmid>[@<hostname>[:<port>]]Where<lvmid>isthelocalvmidentifierforthetargetJavavirtualmachine,typicallyaprocessid;<hostname>isthenameofthehostrunningthetargetJavavirtualmachine;and<port>istheportnumberforthermiregistryonthetargethost.SeethejvmstatdocumentationforamorecompletedescriptionoftheVirtualMachineIdentifier.<lines>Numberofsamplesbetweenheaderlines.<interval>Samplinginterval.Thefollowingformsareallowed:<n>[\"ms\"|\"s\"]Where<n>isanintegerandthesuffixspecifiestheunitsasmilliseconds(\"ms\")orseconds(\"s\").Thedefaultunitsare\"ms\".<count>Numberofsamplestotakebeforeterminating.-J<flag>Pass<flag>directlytotheruntimesystem.-?-h--helpPrintsthishelpmessage.-helpPrintsthishelpmessage.", String.join("", jstat("--help")).replaceAll("\\s+", ""));
        assertEquals("Usage:jstat--help|-optionsjstat-<option>[-t][-h<lines>]<vmid>[<interval>[<count>]]Definitions:<option>Anoptionreportedbythe-optionsoption<vmid>VirtualMachineIdentifier.Avmidtakesthefollowingform:<lvmid>[@<hostname>[:<port>]]Where<lvmid>isthelocalvmidentifierforthetargetJavavirtualmachine,typicallyaprocessid;<hostname>isthenameofthehostrunningthetargetJavavirtualmachine;and<port>istheportnumberforthermiregistryonthetargethost.SeethejvmstatdocumentationforamorecompletedescriptionoftheVirtualMachineIdentifier.<lines>Numberofsamplesbetweenheaderlines.<interval>Samplinginterval.Thefollowingformsareallowed:<n>[\"ms\"|\"s\"]Where<n>isanintegerandthesuffixspecifiestheunitsasmilliseconds(\"ms\")orseconds(\"s\").Thedefaultunitsare\"ms\".<count>Numberofsamplestotakebeforeterminating.-J<flag>Pass<flag>directlytotheruntimesystem.-?-h--helpPrintsthishelpmessage.-helpPrintsthishelpmessage.", String.join("", jstat()).replaceAll("\\s+", ""));
    }
}
