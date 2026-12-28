/*
 * Copyright (c) 2023, 2025, Oracle and/or its affiliates. All rights reserved.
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
 * @test id=actalisauthenticationrootca
 * @bug 8189131
 * @summary Interoperability tests with Actalis CA
 * Before this test set to manual, the original timeout
 * value is 180
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp
 *  CAInterop actalisauthenticationrootca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp
 *  -Dcom.sun.security.ocsp.useget=false
 *  CAInterop actalisauthenticationrootca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp
 *  CAInterop actalisauthenticationrootca CRL
 */

/*
 * @test id=amazonrootca1
 * @bug 8233223
 * @summary Interoperability tests with Amazon's CA1
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca1 CRL
 */

/*
 * @test id=amazonrootca2
 * @bug 8233223
 * @summary Interoperability tests with Amazon's CA2
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca2 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca2 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca2 CRL
 */

/*
 * @test id=amazonrootca3
 * @bug 8233223
 * @summary Interoperability tests with Amazon's CA3
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca3 CRL
 */

/*
 * @test id=amazonrootca4
 * @bug 8233223
 * @summary Interoperability tests with Amazon's CA4
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca4 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca4 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca4 CRL
 */

/*
 * @test id=buypassclass2ca
 * @bug 8189131
 * @summary Interoperability tests with Buypass Class 2 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass2ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop buypassclass2ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass2ca CRL
 */

/*
 * @test id=buypassclass3ca
 * @bug 8189131
 * @summary Interoperability tests with Buypass Class 3 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass3ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop buypassclass3ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass3ca CRL
 */

/*
 * @test id=comodorsaca
 * @bug 8189131
 * @summary Interoperability tests with Comodo RSA CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop comodorsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop comodorsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop comodorsaca CRL
 */

/*
 * @test id=comodoeccca
 * @bug 8189131
 * @summary Interoperability tests with Comodo ECC CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop comodoeccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop comodoeccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop comodoeccca CRL
 */

/*
 * @test id=usertrustrsaca
 * @bug 8189131
 * @summary Interoperability tests with Comodo userTrust RSA CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop usertrustrsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop usertrustrsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop usertrustrsaca CRL
 */

/*
 * @test id=usertrusteccca
 * @bug 8189131
 * @summary Interoperability tests with Comodo userTrust ECC CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop usertrusteccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop usertrusteccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop usertrusteccca CRL
 */

/*
 * @test id=letsencryptisrgx1
 * @bug 8189131
 * @summary Interoperability tests with Let's Encrypt ISRG Root X1 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop letsencryptisrgx1 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop letsencryptisrgx1 DEFAULT
 */

/*
 * @test id=letsencryptisrgx2
 * @bug 8317374
 * @summary Interoperability tests with Let's Encrypt ISRG Root X2 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop letsencryptisrgx2 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop letsencryptisrgx2 DEFAULT
 */

/*
 * @test id=globalsignrootcar6
 * @bug 8216577
 * @summary Interoperability tests with GlobalSign R6 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsignrootcar6 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsignrootcar6 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop globalsignrootcar6 CRL
 */

/*
 * @test id=entrustrootcaec1
 * @bug 8195774
 * @summary Interoperability tests with Entrust CAs
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop entrustrootcaec1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop entrustrootcaec1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop entrustrootcaec1 CRL
 */

/*
 * @test id=entrustrootcag4
 * @bug 8243321
 * @summary Interoperability tests with Entrust CAs
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop entrustrootcag4 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop entrustrootcag4 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop entrustrootcag4 CRL
 */

/*
 * @test id=godaddyrootg2ca
 * @bug 8196141
 * @summary Interoperability tests with GoDaddy CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop godaddyrootg2ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop godaddyrootg2ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop godaddyrootg2ca CRL
 */

/*
 * @test id=starfieldrootg2ca
 * @bug 8196141
 * @summary Interoperability tests with Starfield CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop starfieldrootg2ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop starfieldrootg2ca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop starfieldrootg2ca CRL
 */

/*
 * @test id=globalsigneccrootcar4
 * @bug 8307134
 * @summary Interoperability tests with Google's GlobalSign R4 and GTS Root certificates
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsigneccrootcar4 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsigneccrootcar4 DEFAULT
 */

/*
 * @test id=gtsrootcar1
 * @bug 8307134
 * @summary Interoperability tests with Google's GlobalSign R4 and GTS Root certificates
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootcar1 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootcar1 DEFAULT
 */

/*
 * @test id=gtsrootcar2
 * @bug 8307134
 * @summary Interoperability tests with Google's GlobalSign R4 and GTS Root certificates
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootcar2 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootcar2 DEFAULT
 */

/*
 * @test id=gtsrootecccar3
 * @bug 8307134
 * @summary Interoperability tests with Google's GlobalSign R4 and GTS Root certificates
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootecccar3 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootecccar3 DEFAULT
 */

/*
 * @test id=gtsrootecccar4
 * @bug 8307134
 * @summary Interoperability tests with Google's GlobalSign R4 and GTS Root certificates
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootecccar4 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootecccar4 DEFAULT
 */

/*
 * @test id=microsoftecc2017
 * @bug 8304760
 * @summary Interoperability tests with Microsoft TLS root CAs
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop microsoftecc2017 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop microsoftecc2017 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop microsoftecc2017 CRL
 */

/*
 * @test id=microsoftrsa2017
 * @bug 8304760
 * @summary Interoperability tests with Microsoft TLS root CAs
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop microsoftrsa2017 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop microsoftrsa2017 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop microsoftrsa2017 CRL
 */

/*
 * @test id=quovadisrootca1g3
 * @bug 8189131
 * @summary Interoperability tests with QuoVadis Root CA1 G3 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop quovadisrootca1g3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop quovadisrootca1g3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop quovadisrootca1g3 CRL
 */

/*
 * @test id=quovadisrootca2g3
 * @bug 8189131
 * @summary Interoperability tests with QuoVadis Root CA2 G3 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop quovadisrootca2g3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop quovadisrootca2g3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop quovadisrootca2g3 CRL
 */

/*
 * @test id=quovadisrootca3g3
 * @bug 8189131
 * @summary Interoperability tests with QuoVadis Root CA3 G3 CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop quovadisrootca3g3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop quovadisrootca3g3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop quovadisrootca3g3 CRL
 */

/*
 * @test id=digicerttlseccrootg5
 * @bug 8318759
 * @summary Interoperability tests with DigiCert TLS ECC P384 Root G5
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop digicerttlseccrootg5 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop digicerttlseccrootg5 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop digicerttlseccrootg5 CRL
 */

/*
 * @test id=digicerttlsrsarootg5
 * @bug 8318759
 * @summary Interoperability tests with DigiCert TLS RSA4096 Root G5
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop digicerttlsrsarootg5 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop digicerttlsrsarootg5 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop digicerttlsrsarootg5 CRL
 */

/*
 * @test id=sslrootrsaca
 * @bug 8243320
 * @summary Interoperability tests with SSL.com's RSA CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sslrootrsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sslrootrsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop sslrootrsaca CRL
 */

/*
 * @test id=sslrootevrsaca
 * @bug 8243320
 * @summary Interoperability tests with SSL.com's EV RSA CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sslrootevrsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sslrootevrsaca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop sslrootevrsaca CRL
 */

/*
 * @test id=sslrooteccca
 * @bug 8243320
 * @summary Interoperability tests with SSL.com's ECC CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sslrooteccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sslrooteccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop sslrooteccca CRL
 */

/*
 * @test id=teliasonerarootcav1
 * @bug 8210432
 * @summary Interoperability tests with TeliaSonera Root CA v1
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop teliasonerarootcav1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop teliasonerarootcav1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop teliasonerarootcav1 CRL
 */

/*
 * @test id=twcaglobalrootca
 * @bug 8305975
 * @summary Interoperability tests with TWCA Global Root CA from TAIWAN-CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop twcaglobalrootca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop twcaglobalrootca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop twcaglobalrootca CRL
 */

/*
 * @test id=certignarootca
 * @bug 8314960
 * @summary Interoperability tests with Certigna Root CAs from Dhimyotis
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop certignarootca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop certignarootca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop certignarootca CRL
 */

/*
 * @test id=affirmtrustcommercialca
 * @bug 8040012
 * @summary Interoperability tests with AffirmTrust Commercial CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustcommercialca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustcommercialca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustcommercialca CRL
 */

/*
 * @test id=affirmtrustnetworkingca
 * @bug 8040012
 * @summary Interoperability tests with AffirmTrust Networking CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustnetworkingca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustnetworkingca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustnetworkingca CRL
 */

/*
 * @test id=affirmtrustpremiumca
 * @bug 8040012
 * @summary Interoperability tests with AffirmTrust Premium CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustpremiumca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustpremiumca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustpremiumca CRL
 */

/*
 * @test id=affirmtrustpremiumeccca
 * @bug 8040012
 * @summary Interoperability tests with AffirmTrust Premium ECC CA
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustpremiumeccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustpremiumeccca OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustpremiumeccca CRL
 */

/*
 * @test id=teliarootcav2
 * @bug 8317373
 * @summary Interoperability tests with Telia Root CA V2
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop teliarootcav2 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop teliarootcav2 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop teliarootcav2 CRL
 */

/*
 * @test id=emsignrootcag1
 * @bug 8319187
 * @summary Interoperability tests with eMudhra Root CA G1
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop emsignrootcag1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop emsignrootcag1 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop emsignrootcag1 CRL
 */

/*
 * @test id=emsigneccrootcag3
 * @bug 8319187
 * @summary Interoperability tests with eMudhra ECC Root CA G3
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop emsigneccrootcag3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop emsigneccrootcag3 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop emsigneccrootcag3 CRL
 */

/*
 * @test id=certainlyrootr1
 * @bug 8321408
 * @summary Interoperability tests with Certainly Root R1
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop certainlyrootr1 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop certainlyrootr1 DEFAULT
 */

/*
 * @test id=certainlyroote1
 * @bug 8321408
 * @summary Interoperability tests with Certainly Root E1
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop certainlyroote1 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop certainlyroote1 DEFAULT
 */

/*
 * @test id=globalsignr46
 * @bug 8316138
 * @summary Interoperability tests with GlobalSign Root R46
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsignr46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsignr46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop globalsignr46 CRL
 */

/*
 * @test id=globalsigne46
 * @bug 8316138
 * @summary Interoperability tests with GlobalSign Root E46
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsigne46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsigne46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop globalsigne46 CRL
 */

/*
 * @test id=ssltlsrootecc2022
 * @bug 8341057
 * @summary Interoperability tests with SSL TLS 2022 root CAs
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop ssltlsrootecc2022 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop ssltlsrootecc2022 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop ssltlsrootecc2022 CRL
 */

/*
 * @test id=ssltlsrootrsa2022
 * @bug 8341057
 * @summary Interoperability tests with SSL TLS 2022 root CAs
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop ssltlsrootrsa2022 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop ssltlsrootrsa2022 DEFAULT
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop ssltlsrootrsa2022 CRL
 */

/*
 * @test id=sectigotlsrootr46
 * @bug 8359170
 * @summary Interoperability tests with Sectigo Public Server Authentication
 * Root R46
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop
 * sectigotlsrootr46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp
 * -Dcom.sun.security.ocsp.useget=false CAInterop sectigotlsrootr46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop
 * sectigotlsrootr46 CRL
 */

/*
 * @test id=sectigotlsroote46
 * @bug 8359170
 * @summary Interoperability tests with Sectigo Public Server Authentication
 * Root E46
 * @library /test/lib
 * @build jtreg.SkippedException ValidatePathWithURL CAInterop
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop
 * sectigotlsroote46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath,ocsp
 * -Dcom.sun.security.ocsp.useget=false CAInterop sectigotlsroote46 OCSP
 * @run main/othervm/manual -Djava.security.debug=certpath CAInterop
 * sectigotlsroote46 CRL
 */

/**
 * Collection of certificate validation tests for interoperability with external CAs.
 * These tests are marked as manual as they depend on external infrastructure and may fail
 * with external reasons, for instance - change in CA test portal.
 */
public class CAInterop {

    /**
     * Returns the test configuration for CA
     *
     * @param alias from the cacerts file without [jdk]
     * @return CATestURLs
     */
    private CATestURLs getTestURLs(String alias) {
        return switch (alias) {
            case "actalisauthenticationrootca" ->
                    new CATestURLs("https://ssltest-active.actalis.it",
                            "https://ssltest-revoked.actalis.it");

            case "amazonrootca1" ->
                    new CATestURLs("https://valid.rootca1.demo.amazontrust.com",
                    "https://revoked.rootca1.demo.amazontrust.com");
            case "amazonrootca2" ->
                    new CATestURLs("https://valid.rootca2.demo.amazontrust.com",
                    "https://revoked.rootca2.demo.amazontrust.com");
            case "amazonrootca3" ->
                    new CATestURLs("https://valid.rootca3.demo.amazontrust.com",
                    "https://revoked.rootca3.demo.amazontrust.com");
            case "amazonrootca4" ->
                    new CATestURLs("https://valid.rootca4.demo.amazontrust.com",
                    "https://revoked.rootca4.demo.amazontrust.com");

            case "buypassclass2ca" ->
                    new CATestURLs("https://valid.business.ca22.ssl.buypass.no",
                    "https://revoked.business.ca22.ssl.buypass.no");
            case "buypassclass3ca" ->
                    new CATestURLs("https://valid.qcevident.ca23.ssl.buypass.no",
                    "https://revoked.qcevident.ca23.ssl.buypass.no");

            case "comodorsaca" ->
                    new CATestURLs("https://comodorsacertificationauthority-ev.comodoca.com",
                    "https://comodorsacertificationauthority-ev.comodoca.com:444");
            case "comodoeccca" ->
                    new CATestURLs("https://comodoecccertificationauthority-ev.comodoca.com",
                    "https://comodoecccertificationauthority-ev.comodoca.com:444");
            case "usertrustrsaca" ->
                    new CATestURLs("https://usertrustrsacertificationauthority-ev.comodoca.com",
                    "https://usertrustrsacertificationauthority-ev.comodoca.com:444");
            case "usertrusteccca" ->
                    new CATestURLs("https://usertrustecccertificationauthority-ev.comodoca.com",
                    "https://usertrustecccertificationauthority-ev.comodoca.com:444");

            case "letsencryptisrgx1" ->
                    new CATestURLs("https://valid-isrgrootx1.letsencrypt.org",
                            "https://revoked-isrgrootx1.letsencrypt.org");
            case "letsencryptisrgx2" ->
                    new CATestURLs("https://valid-isrgrootx2.letsencrypt.org",
                            "https://revoked-isrgrootx2.letsencrypt.org");

            case "globalsignrootcar6" ->
                    new CATestURLs("https://valid.r6.roots.globalsign.com",
                            "https://revoked.r6.roots.globalsign.com");

            case "entrustrootcaec1" ->
                    new CATestURLs("https://validec.entrust.net",
                            "https://revokedec.entrust.net");
            case "entrustrootcag4" ->
                    new CATestURLs("https://validg4.entrust.net",
                            "https://revokedg4.entrust.net");

            case "godaddyrootg2ca" ->
                    new CATestURLs("https://valid.gdig2.catest.godaddy.com",
                    "https://revoked.gdig2.catest.godaddy.com");
            case "starfieldrootg2ca" ->
                    new CATestURLs("https://valid.sfig2.catest.starfieldtech.com",
                    "https://revoked.sfig2.catest.starfieldtech.com");

            case "globalsigneccrootcar4" ->
                    new CATestURLs("https://good.gsr4.demosite.pki.goog",
                    "https://revoked.gsr4.demosite.pki.goog");
            case "gtsrootcar1" ->
                    new CATestURLs("https://good.gtsr1.demosite.pki.goog",
                    "https://revoked.gtsr1.demosite.pki.goog");
            case "gtsrootcar2" ->
                    new CATestURLs("https://good.gtsr2.demosite.pki.goog",
                    "https://revoked.gtsr2.demosite.pki.goog");
            case "gtsrootecccar3" ->
                    new CATestURLs("https://good.gtsr3.demosite.pki.goog",
                    "https://revoked.gtsr3.demosite.pki.goog");
            case "gtsrootecccar4" ->
                    new CATestURLs("https://good.gtsr4.demosite.pki.goog",
                    "https://revoked.gtsr4.demosite.pki.goog");

            case "microsoftecc2017" ->
                    new CATestURLs("https://acteccroot2017.pki.microsoft.com",
                    "https://rvkeccroot2017.pki.microsoft.com");
            case "microsoftrsa2017" ->
                    new CATestURLs("https://actrsaroot2017.pki.microsoft.com",
                    "https://rvkrsaroot2017.pki.microsoft.com");

            // Test URLs are listed at https://www.digicert.com/kb/digicert-root-certificates.htm
            case "quovadisrootca1g3" ->
                    new CATestURLs("https://quovadis-root-ca-1-g3.chain-demos.digicert.com",
                    "https://quovadis-root-ca-1-g3-revoked.chain-demos.digicert.com");
            case "quovadisrootca2g3" ->
                    new CATestURLs("https://quovadis-root-ca-2-g3.chain-demos.digicert.com",
                    "https://quovadis-root-ca-2-g3-revoked.chain-demos.digicert.com");
            case "quovadisrootca3g3" ->
                    new CATestURLs("https://quovadis-root-ca-3-g3.chain-demos.digicert.com",
                    "https://quovadis-root-ca-3-g3-revoked.chain-demos.digicert.com");
            case "digicerttlseccrootg5" ->
                    new CATestURLs("https://digicert-tls-ecc-p384-root-g5.chain-demos.digicert.com",
                            "https://digicert-tls-ecc-p384-root-g5-revoked.chain-demos.digicert.com");
            case "digicerttlsrsarootg5" ->
                    new CATestURLs("https://digicert-tls-rsa4096-root-g5.chain-demos.digicert.com",
                            "https://digicert-tls-rsa4096-root-g5-revoked.chain-demos.digicert.com");

            case "sslrootrsaca" ->
                    new CATestURLs("https://test-dv-rsa.ssl.com",
                    "https://revoked-rsa-dv.ssl.com");
            case "sslrootevrsaca" ->
                    new CATestURLs("https://test-ev-rsa.ssl.com",
                    "https://revoked-rsa-ev.ssl.com");
            case "sslrooteccca" ->
                    new CATestURLs("https://test-dv-ecc.ssl.com",
                    "https://revoked-ecc-dv.ssl.com");

            case "teliasonerarootcav1" ->
                    new CATestURLs("https://juolukka.cover.sonera.net:10443",
                            "https://juolukka.cover.sonera.net:10444");

            case "twcaglobalrootca" ->
                    new CATestURLs("https://evssldemo6.twca.com.tw",
                            "https://evssldemo7.twca.com.tw");

            case "certignarootca" ->
                    new CATestURLs("https://valid.servicesca.dhimyotis.com",
                            "https://revoked.servicesca.dhimyotis.com");

            // These are listed at https://www.affirmtrust.com/resources/
            case "affirmtrustcommercialca" ->
                    new CATestURLs("https://validcommercial.affirmtrust.com",
                            "https://revokedcommercial.affirmtrust.com");
            case "affirmtrustnetworkingca" ->
                    new CATestURLs("https://validnetworking.affirmtrust.com",
                            "https://revokednetworking.affirmtrust.com");
            case "affirmtrustpremiumca" ->
                    new CATestURLs("https://validpremium.affirmtrust.com",
                            "https://revokedpremium.affirmtrust.com");
            case "affirmtrustpremiumeccca" ->
                    new CATestURLs("https://validpremiumecc.affirmtrust.com",
                            "https://revokedpremiumecc.affirmtrust.com");

            case "teliarootcav2" ->
                    new CATestURLs("https://juolukka.cover.telia.fi:10600",
                            "https://juolukka.cover.telia.fi:10601");

            case "emsignrootcag1" ->
                    new CATestURLs("https://testovg1.emsign.com/RootOVG1.html",
                            "https://testovg1r.emsign.com/RootOVG1MR.html");
            case "emsigneccrootcag3" ->
                    new CATestURLs("https://testovg3.emsign.com/RootOVG3.html",
                            "https://testovg3r.emsign.com/RootOVG3MR.html");

            case "certainlyrootr1" ->
                    new CATestURLs("https://valid.root-r1.certainly.com",
                            "https://revoked.root-r1.certainly.com");
            case "certainlyroote1" ->
                    new CATestURLs("https://valid.root-e1.certainly.com",
                            "https://revoked.root-e1.certainly.com");

            case "globalsignr46" ->
                    new CATestURLs("https://valid.r46.roots.globalsign.com",
                            "https://revoked.r46.roots.globalsign.com");
            case "globalsigne46" ->
                    new CATestURLs("https://valid.e46.roots.globalsign.com",
                            "https://revoked.e46.roots.globalsign.com");

            case "ssltlsrootecc2022" ->
                    new CATestURLs("https://test-root-2022-ecc.ssl.com",
                            "https://revoked-root-2022-ecc.ssl.com");
            case "ssltlsrootrsa2022" ->
                    new CATestURLs("https://test-root-2022-rsa.ssl.com",
                            "https://revoked-root-2022-rsa.ssl.com");

            case "sectigotlsrootr46" ->
                    new CATestURLs("https://sectigopublicserverauthenticationrootr46-ev.sectigo.com",
                            "https://sectigopublicserverauthenticationrootr46-ev.sectigo.com:444");
            case "sectigotlsroote46" ->
                    new CATestURLs("https://sectigopublicserverauthenticationroote46-ev.sectigo.com",
                            "https://sectigopublicserverauthenticationroote46-ev.sectigo.com:444");

            default -> throw new RuntimeException("No test setup found for: " + alias);
        };
    }

    static class RegressionTest {
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop actalisauthenticationrootca OCSP")
        @org.junit.jupiter.api.Test
        void regression1() throws Throwable {
            String[] args = {"actalisauthenticationrootca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop actalisauthenticationrootca OCSP")
        @org.junit.jupiter.api.Test
        void regression2() throws Throwable {
            String[] args = {"actalisauthenticationrootca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop actalisauthenticationrootca CRL")
        @org.junit.jupiter.api.Test
        void regression3() throws Throwable {
            String[] args = {"actalisauthenticationrootca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca1 OCSP")
        @org.junit.jupiter.api.Test
        void regression4() throws Throwable {
            String[] args = {"amazonrootca1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca1 OCSP")
        @org.junit.jupiter.api.Test
        void regression5() throws Throwable {
            String[] args = {"amazonrootca1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca1 CRL")
        @org.junit.jupiter.api.Test
        void regression6() throws Throwable {
            String[] args = {"amazonrootca1", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca2 OCSP")
        @org.junit.jupiter.api.Test
        void regression7() throws Throwable {
            String[] args = {"amazonrootca2", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca2 OCSP")
        @org.junit.jupiter.api.Test
        void regression8() throws Throwable {
            String[] args = {"amazonrootca2", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca2 CRL")
        @org.junit.jupiter.api.Test
        void regression9() throws Throwable {
            String[] args = {"amazonrootca2", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca3 OCSP")
        @org.junit.jupiter.api.Test
        void regression10() throws Throwable {
            String[] args = {"amazonrootca3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca3 OCSP")
        @org.junit.jupiter.api.Test
        void regression11() throws Throwable {
            String[] args = {"amazonrootca3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca3 CRL")
        @org.junit.jupiter.api.Test
        void regression12() throws Throwable {
            String[] args = {"amazonrootca3", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop amazonrootca4 OCSP")
        @org.junit.jupiter.api.Test
        void regression13() throws Throwable {
            String[] args = {"amazonrootca4", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop amazonrootca4 OCSP")
        @org.junit.jupiter.api.Test
        void regression14() throws Throwable {
            String[] args = {"amazonrootca4", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop amazonrootca4 CRL")
        @org.junit.jupiter.api.Test
        void regression15() throws Throwable {
            String[] args = {"amazonrootca4", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass2ca OCSP")
        @org.junit.jupiter.api.Test
        void regression16() throws Throwable {
            String[] args = {"buypassclass2ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop buypassclass2ca OCSP")
        @org.junit.jupiter.api.Test
        void regression17() throws Throwable {
            String[] args = {"buypassclass2ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass2ca CRL")
        @org.junit.jupiter.api.Test
        void regression18() throws Throwable {
            String[] args = {"buypassclass2ca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass3ca OCSP")
        @org.junit.jupiter.api.Test
        void regression19() throws Throwable {
            String[] args = {"buypassclass3ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop buypassclass3ca OCSP")
        @org.junit.jupiter.api.Test
        void regression20() throws Throwable {
            String[] args = {"buypassclass3ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop buypassclass3ca CRL")
        @org.junit.jupiter.api.Test
        void regression21() throws Throwable {
            String[] args = {"buypassclass3ca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop comodorsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression22() throws Throwable {
            String[] args = {"comodorsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop comodorsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression23() throws Throwable {
            String[] args = {"comodorsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop comodorsaca CRL")
        @org.junit.jupiter.api.Test
        void regression24() throws Throwable {
            String[] args = {"comodorsaca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop comodoeccca OCSP")
        @org.junit.jupiter.api.Test
        void regression25() throws Throwable {
            String[] args = {"comodoeccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop comodoeccca OCSP")
        @org.junit.jupiter.api.Test
        void regression26() throws Throwable {
            String[] args = {"comodoeccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop comodoeccca CRL")
        @org.junit.jupiter.api.Test
        void regression27() throws Throwable {
            String[] args = {"comodoeccca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop usertrustrsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression28() throws Throwable {
            String[] args = {"usertrustrsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop usertrustrsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression29() throws Throwable {
            String[] args = {"usertrustrsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop usertrustrsaca CRL")
        @org.junit.jupiter.api.Test
        void regression30() throws Throwable {
            String[] args = {"usertrustrsaca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop usertrusteccca OCSP")
        @org.junit.jupiter.api.Test
        void regression31() throws Throwable {
            String[] args = {"usertrusteccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop usertrusteccca OCSP")
        @org.junit.jupiter.api.Test
        void regression32() throws Throwable {
            String[] args = {"usertrusteccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop usertrusteccca CRL")
        @org.junit.jupiter.api.Test
        void regression33() throws Throwable {
            String[] args = {"usertrusteccca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop letsencryptisrgx1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression34() throws Throwable {
            String[] args = {"letsencryptisrgx1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop letsencryptisrgx1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression35() throws Throwable {
            String[] args = {"letsencryptisrgx1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop letsencryptisrgx2 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression36() throws Throwable {
            String[] args = {"letsencryptisrgx2", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop letsencryptisrgx2 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression37() throws Throwable {
            String[] args = {"letsencryptisrgx2", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsignrootcar6 OCSP")
        @org.junit.jupiter.api.Test
        void regression38() throws Throwable {
            String[] args = {"globalsignrootcar6", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsignrootcar6 OCSP")
        @org.junit.jupiter.api.Test
        void regression39() throws Throwable {
            String[] args = {"globalsignrootcar6", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop globalsignrootcar6 CRL")
        @org.junit.jupiter.api.Test
        void regression40() throws Throwable {
            String[] args = {"globalsignrootcar6", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop entrustrootcaec1 OCSP")
        @org.junit.jupiter.api.Test
        void regression41() throws Throwable {
            String[] args = {"entrustrootcaec1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop entrustrootcaec1 OCSP")
        @org.junit.jupiter.api.Test
        void regression42() throws Throwable {
            String[] args = {"entrustrootcaec1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop entrustrootcaec1 CRL")
        @org.junit.jupiter.api.Test
        void regression43() throws Throwable {
            String[] args = {"entrustrootcaec1", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop entrustrootcag4 OCSP")
        @org.junit.jupiter.api.Test
        void regression44() throws Throwable {
            String[] args = {"entrustrootcag4", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop entrustrootcag4 OCSP")
        @org.junit.jupiter.api.Test
        void regression45() throws Throwable {
            String[] args = {"entrustrootcag4", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop entrustrootcag4 CRL")
        @org.junit.jupiter.api.Test
        void regression46() throws Throwable {
            String[] args = {"entrustrootcag4", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop godaddyrootg2ca OCSP")
        @org.junit.jupiter.api.Test
        void regression47() throws Throwable {
            String[] args = {"godaddyrootg2ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop godaddyrootg2ca OCSP")
        @org.junit.jupiter.api.Test
        void regression48() throws Throwable {
            String[] args = {"godaddyrootg2ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop godaddyrootg2ca CRL")
        @org.junit.jupiter.api.Test
        void regression49() throws Throwable {
            String[] args = {"godaddyrootg2ca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop starfieldrootg2ca OCSP")
        @org.junit.jupiter.api.Test
        void regression50() throws Throwable {
            String[] args = {"starfieldrootg2ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop starfieldrootg2ca OCSP")
        @org.junit.jupiter.api.Test
        void regression51() throws Throwable {
            String[] args = {"starfieldrootg2ca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop starfieldrootg2ca CRL")
        @org.junit.jupiter.api.Test
        void regression52() throws Throwable {
            String[] args = {"starfieldrootg2ca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsigneccrootcar4 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression53() throws Throwable {
            String[] args = {"globalsigneccrootcar4", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsigneccrootcar4 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression54() throws Throwable {
            String[] args = {"globalsigneccrootcar4", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootcar1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression55() throws Throwable {
            String[] args = {"gtsrootcar1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootcar1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression56() throws Throwable {
            String[] args = {"gtsrootcar1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootcar2 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression57() throws Throwable {
            String[] args = {"gtsrootcar2", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootcar2 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression58() throws Throwable {
            String[] args = {"gtsrootcar2", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootecccar3 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression59() throws Throwable {
            String[] args = {"gtsrootecccar3", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootecccar3 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression60() throws Throwable {
            String[] args = {"gtsrootecccar3", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop gtsrootecccar4 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression61() throws Throwable {
            String[] args = {"gtsrootecccar4", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop gtsrootecccar4 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression62() throws Throwable {
            String[] args = {"gtsrootecccar4", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop microsoftecc2017 OCSP")
        @org.junit.jupiter.api.Test
        void regression63() throws Throwable {
            String[] args = {"microsoftecc2017", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop microsoftecc2017 OCSP")
        @org.junit.jupiter.api.Test
        void regression64() throws Throwable {
            String[] args = {"microsoftecc2017", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop microsoftecc2017 CRL")
        @org.junit.jupiter.api.Test
        void regression65() throws Throwable {
            String[] args = {"microsoftecc2017", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop microsoftrsa2017 OCSP")
        @org.junit.jupiter.api.Test
        void regression66() throws Throwable {
            String[] args = {"microsoftrsa2017", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop microsoftrsa2017 OCSP")
        @org.junit.jupiter.api.Test
        void regression67() throws Throwable {
            String[] args = {"microsoftrsa2017", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop microsoftrsa2017 CRL")
        @org.junit.jupiter.api.Test
        void regression68() throws Throwable {
            String[] args = {"microsoftrsa2017", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop quovadisrootca1g3 OCSP")
        @org.junit.jupiter.api.Test
        void regression69() throws Throwable {
            String[] args = {"quovadisrootca1g3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop quovadisrootca1g3 OCSP")
        @org.junit.jupiter.api.Test
        void regression70() throws Throwable {
            String[] args = {"quovadisrootca1g3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop quovadisrootca1g3 CRL")
        @org.junit.jupiter.api.Test
        void regression71() throws Throwable {
            String[] args = {"quovadisrootca1g3", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop quovadisrootca2g3 OCSP")
        @org.junit.jupiter.api.Test
        void regression72() throws Throwable {
            String[] args = {"quovadisrootca2g3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop quovadisrootca2g3 OCSP")
        @org.junit.jupiter.api.Test
        void regression73() throws Throwable {
            String[] args = {"quovadisrootca2g3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop quovadisrootca2g3 CRL")
        @org.junit.jupiter.api.Test
        void regression74() throws Throwable {
            String[] args = {"quovadisrootca2g3", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop quovadisrootca3g3 OCSP")
        @org.junit.jupiter.api.Test
        void regression75() throws Throwable {
            String[] args = {"quovadisrootca3g3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop quovadisrootca3g3 OCSP")
        @org.junit.jupiter.api.Test
        void regression76() throws Throwable {
            String[] args = {"quovadisrootca3g3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop quovadisrootca3g3 CRL")
        @org.junit.jupiter.api.Test
        void regression77() throws Throwable {
            String[] args = {"quovadisrootca3g3", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop digicerttlseccrootg5 OCSP")
        @org.junit.jupiter.api.Test
        void regression78() throws Throwable {
            String[] args = {"digicerttlseccrootg5", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop digicerttlseccrootg5 OCSP")
        @org.junit.jupiter.api.Test
        void regression79() throws Throwable {
            String[] args = {"digicerttlseccrootg5", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop digicerttlseccrootg5 CRL")
        @org.junit.jupiter.api.Test
        void regression80() throws Throwable {
            String[] args = {"digicerttlseccrootg5", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop digicerttlsrsarootg5 OCSP")
        @org.junit.jupiter.api.Test
        void regression81() throws Throwable {
            String[] args = {"digicerttlsrsarootg5", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop digicerttlsrsarootg5 OCSP")
        @org.junit.jupiter.api.Test
        void regression82() throws Throwable {
            String[] args = {"digicerttlsrsarootg5", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop digicerttlsrsarootg5 CRL")
        @org.junit.jupiter.api.Test
        void regression83() throws Throwable {
            String[] args = {"digicerttlsrsarootg5", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sslrootrsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression84() throws Throwable {
            String[] args = {"sslrootrsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sslrootrsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression85() throws Throwable {
            String[] args = {"sslrootrsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop sslrootrsaca CRL")
        @org.junit.jupiter.api.Test
        void regression86() throws Throwable {
            String[] args = {"sslrootrsaca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sslrootevrsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression87() throws Throwable {
            String[] args = {"sslrootevrsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sslrootevrsaca OCSP")
        @org.junit.jupiter.api.Test
        void regression88() throws Throwable {
            String[] args = {"sslrootevrsaca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop sslrootevrsaca CRL")
        @org.junit.jupiter.api.Test
        void regression89() throws Throwable {
            String[] args = {"sslrootevrsaca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sslrooteccca OCSP")
        @org.junit.jupiter.api.Test
        void regression90() throws Throwable {
            String[] args = {"sslrooteccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sslrooteccca OCSP")
        @org.junit.jupiter.api.Test
        void regression91() throws Throwable {
            String[] args = {"sslrooteccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop sslrooteccca CRL")
        @org.junit.jupiter.api.Test
        void regression92() throws Throwable {
            String[] args = {"sslrooteccca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop teliasonerarootcav1 OCSP")
        @org.junit.jupiter.api.Test
        void regression93() throws Throwable {
            String[] args = {"teliasonerarootcav1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop teliasonerarootcav1 OCSP")
        @org.junit.jupiter.api.Test
        void regression94() throws Throwable {
            String[] args = {"teliasonerarootcav1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop teliasonerarootcav1 CRL")
        @org.junit.jupiter.api.Test
        void regression95() throws Throwable {
            String[] args = {"teliasonerarootcav1", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop twcaglobalrootca OCSP")
        @org.junit.jupiter.api.Test
        void regression96() throws Throwable {
            String[] args = {"twcaglobalrootca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop twcaglobalrootca OCSP")
        @org.junit.jupiter.api.Test
        void regression97() throws Throwable {
            String[] args = {"twcaglobalrootca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop twcaglobalrootca CRL")
        @org.junit.jupiter.api.Test
        void regression98() throws Throwable {
            String[] args = {"twcaglobalrootca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop certignarootca OCSP")
        @org.junit.jupiter.api.Test
        void regression99() throws Throwable {
            String[] args = {"certignarootca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop certignarootca OCSP")
        @org.junit.jupiter.api.Test
        void regression100() throws Throwable {
            String[] args = {"certignarootca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop certignarootca CRL")
        @org.junit.jupiter.api.Test
        void regression101() throws Throwable {
            String[] args = {"certignarootca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustcommercialca OCSP")
        @org.junit.jupiter.api.Test
        void regression102() throws Throwable {
            String[] args = {"affirmtrustcommercialca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustcommercialca OCSP")
        @org.junit.jupiter.api.Test
        void regression103() throws Throwable {
            String[] args = {"affirmtrustcommercialca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustcommercialca CRL")
        @org.junit.jupiter.api.Test
        void regression104() throws Throwable {
            String[] args = {"affirmtrustcommercialca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustnetworkingca OCSP")
        @org.junit.jupiter.api.Test
        void regression105() throws Throwable {
            String[] args = {"affirmtrustnetworkingca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustnetworkingca OCSP")
        @org.junit.jupiter.api.Test
        void regression106() throws Throwable {
            String[] args = {"affirmtrustnetworkingca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustnetworkingca CRL")
        @org.junit.jupiter.api.Test
        void regression107() throws Throwable {
            String[] args = {"affirmtrustnetworkingca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustpremiumca OCSP")
        @org.junit.jupiter.api.Test
        void regression108() throws Throwable {
            String[] args = {"affirmtrustpremiumca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustpremiumca OCSP")
        @org.junit.jupiter.api.Test
        void regression109() throws Throwable {
            String[] args = {"affirmtrustpremiumca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustpremiumca CRL")
        @org.junit.jupiter.api.Test
        void regression110() throws Throwable {
            String[] args = {"affirmtrustpremiumca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop affirmtrustpremiumeccca OCSP")
        @org.junit.jupiter.api.Test
        void regression111() throws Throwable {
            String[] args = {"affirmtrustpremiumeccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop affirmtrustpremiumeccca OCSP")
        @org.junit.jupiter.api.Test
        void regression112() throws Throwable {
            String[] args = {"affirmtrustpremiumeccca", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop affirmtrustpremiumeccca CRL")
        @org.junit.jupiter.api.Test
        void regression113() throws Throwable {
            String[] args = {"affirmtrustpremiumeccca", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop teliarootcav2 OCSP")
        @org.junit.jupiter.api.Test
        void regression114() throws Throwable {
            String[] args = {"teliarootcav2", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop teliarootcav2 OCSP")
        @org.junit.jupiter.api.Test
        void regression115() throws Throwable {
            String[] args = {"teliarootcav2", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop teliarootcav2 CRL")
        @org.junit.jupiter.api.Test
        void regression116() throws Throwable {
            String[] args = {"teliarootcav2", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop emsignrootcag1 OCSP")
        @org.junit.jupiter.api.Test
        void regression117() throws Throwable {
            String[] args = {"emsignrootcag1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop emsignrootcag1 OCSP")
        @org.junit.jupiter.api.Test
        void regression118() throws Throwable {
            String[] args = {"emsignrootcag1", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop emsignrootcag1 CRL")
        @org.junit.jupiter.api.Test
        void regression119() throws Throwable {
            String[] args = {"emsignrootcag1", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop emsigneccrootcag3 OCSP")
        @org.junit.jupiter.api.Test
        void regression120() throws Throwable {
            String[] args = {"emsigneccrootcag3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop emsigneccrootcag3 OCSP")
        @org.junit.jupiter.api.Test
        void regression121() throws Throwable {
            String[] args = {"emsigneccrootcag3", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop emsigneccrootcag3 CRL")
        @org.junit.jupiter.api.Test
        void regression122() throws Throwable {
            String[] args = {"emsigneccrootcag3", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop certainlyrootr1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression123() throws Throwable {
            String[] args = {"certainlyrootr1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop certainlyrootr1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression124() throws Throwable {
            String[] args = {"certainlyrootr1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop certainlyroote1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression125() throws Throwable {
            String[] args = {"certainlyroote1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop certainlyroote1 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression126() throws Throwable {
            String[] args = {"certainlyroote1", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsignr46 OCSP")
        @org.junit.jupiter.api.Test
        void regression127() throws Throwable {
            String[] args = {"globalsignr46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsignr46 OCSP")
        @org.junit.jupiter.api.Test
        void regression128() throws Throwable {
            String[] args = {"globalsignr46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop globalsignr46 CRL")
        @org.junit.jupiter.api.Test
        void regression129() throws Throwable {
            String[] args = {"globalsignr46", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop globalsigne46 OCSP")
        @org.junit.jupiter.api.Test
        void regression130() throws Throwable {
            String[] args = {"globalsigne46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop globalsigne46 OCSP")
        @org.junit.jupiter.api.Test
        void regression131() throws Throwable {
            String[] args = {"globalsigne46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop globalsigne46 CRL")
        @org.junit.jupiter.api.Test
        void regression132() throws Throwable {
            String[] args = {"globalsigne46", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop ssltlsrootecc2022 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression133() throws Throwable {
            String[] args = {"ssltlsrootecc2022", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop ssltlsrootecc2022 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression134() throws Throwable {
            String[] args = {"ssltlsrootecc2022", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop ssltlsrootecc2022 CRL")
        @org.junit.jupiter.api.Test
        void regression135() throws Throwable {
            String[] args = {"ssltlsrootecc2022", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop ssltlsrootrsa2022 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression136() throws Throwable {
            String[] args = {"ssltlsrootrsa2022", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop ssltlsrootrsa2022 DEFAULT")
        @org.junit.jupiter.api.Test
        void regression137() throws Throwable {
            String[] args = {"ssltlsrootrsa2022", "DEFAULT"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop ssltlsrootrsa2022 CRL")
        @org.junit.jupiter.api.Test
        void regression138() throws Throwable {
            String[] args = {"ssltlsrootrsa2022", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sectigotlsrootr46 OCSP")
        @org.junit.jupiter.api.Test
        void regression139() throws Throwable {
            String[] args = {"sectigotlsrootr46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sectigotlsrootr46 OCSP")
        @org.junit.jupiter.api.Test
        void regression140() throws Throwable {
            String[] args = {"sectigotlsrootr46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop sectigotlsrootr46 CRL")
        @org.junit.jupiter.api.Test
        void regression141() throws Throwable {
            String[] args = {"sectigotlsrootr46", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp CAInterop sectigotlsroote46 OCSP")
        @org.junit.jupiter.api.Test
        void regression142() throws Throwable {
            String[] args = {"sectigotlsroote46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath,ocsp -Dcom.sun.security.ocsp.useget=false CAInterop sectigotlsroote46 OCSP")
        @org.junit.jupiter.api.Test
        void regression143() throws Throwable {
            String[] args = {"sectigotlsroote46", "OCSP"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    
        @org.junit.jupiter.api.DisplayName("main/othervm/manual -Djava.security.debug=certpath CAInterop sectigotlsroote46 CRL")
        @org.junit.jupiter.api.Test
        void regression144() throws Throwable {
            String[] args = {"sectigotlsroote46", "CRL"};
            if (args.length < 2) {
                throw new RuntimeException("Run as: CAInterop <alias> <OCSP/CRL/DEFAULT>");
            }
    
            String caAlias = args[0];
    
            CAInterop caInterop = new CAInterop(args[1]);
            CATestURLs caTestURLs = caInterop.getTestURLs(caAlias);
    
            caInterop.validate(caAlias + " [jdk]",
                    caTestURLs.getVALID_URL(),
                    caTestURLs.getREVOKED_URL());
        }
    }

    static class CATestURLs {
        final String VALID_URL;
        final String REVOKED_URL;

        public CATestURLs(String validURL,
                           String revokedURL) {
            VALID_URL = validURL;
            REVOKED_URL = revokedURL;
        }

        public String getVALID_URL() {
            return VALID_URL;
        }

        public String getREVOKED_URL() {
            return REVOKED_URL;
        }
    }

    /**
     * Constructor for interoperability test with third party CA.
     *
     * @param revocationMode revocation checking mode to use
     */
    public CAInterop(String revocationMode) {
        if ("CRL".equalsIgnoreCase(revocationMode)) {
            ValidatePathWithURL.enableCRLOnly();
        } else if ("OCSP".equalsIgnoreCase(revocationMode)) {
            ValidatePathWithURL.enableOCSPOnly();
        } else {
            // OCSP and CRL check by default
            ValidatePathWithURL.enableOCSPAndCRL();
        }

        ValidatePathWithURL.logRevocationSettings();
    }

    /**
     * Validates provided URLs using <code>HttpsURLConnection</code> making sure they
     * anchor to the root CA found in <code>cacerts</code> using provided alias.
     *
     * @param caAlias        CA alis from <code>cacerts</code> file
     * @param validCertURL   valid test URL
     * @param revokedCertURL revoked test URL
     * @throws Exception thrown when certificate can't be validated as valid or revoked
     */
    public void validate(String caAlias,
                         String validCertURL,
                         String revokedCertURL) throws Exception {

        ValidatePathWithURL validatePathWithURL = new ValidatePathWithURL(caAlias);

        if (validCertURL != null) {
            validatePathWithURL.validateDomain(validCertURL, false);
        }

        if (revokedCertURL != null) {
            validatePathWithURL.validateDomain(revokedCertURL, true);
        }
    }
}
