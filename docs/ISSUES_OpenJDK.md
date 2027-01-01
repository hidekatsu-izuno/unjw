# OpenJDK で再現した不具合と互換性上の注意点

unjw の開発中に見つけた現象を、OpenJDK 単体で再現した結果とともに記録する。報告番号を記載していない項目はプロジェクト内での観測であり、OpenJDK 側での不具合認定や修正状況は未確認。unjw 側の残課題と判断待ちの項目は [PLAN.md](PLAN.md) で管理する。

末尾の[Tomcat の互換性メモ](#tomcat-jsp-param)は JSP コンテナでの観測であり、OpenJDK 単体の再現試験には含めない。

## OpenJDK で未解決の報告を基にした追加修正

2026-12-26～29 の調査時に JDK Bug System で `issuetype = Bug AND resolution is EMPTY` に該当した報告から、OpenJDK 25 と unjw の Java 25 設定で挙動を確認した。JDK-8137047、JDK-4972154、JDK-8220803、JDK-6546715、JDK-6201156 については、unjw の修正前の判定に旧ソース、修正後の確認に実行結果を用いた。以下は両方で期待値と異なった 277 項目。報告が重複するものや、報告と同じ処理で入力を変えて再現したものを含む。標準ライブラリ全体の調査完了を示す一覧ではない。

| 報告 | 再現条件と修正前の現象 | unjw の修正後の動作 |
| --- | --- | --- |
| [JDK-6228085](https://bugs.openjdk.org/browse/JDK-6228085) | isVisible() が false を返す部品を前に重ねると、背後の部品が座標検索で見つからない。 | [重なる部品の試験](../tests/fixtures/ComponentVisibilityProbe.java)で findComponentAt と getComponentAt がオーバーライドされた可視性を使うようにした。非表示から表示への変更も確認した。 |
| [JDK-4164323](https://bugs.openjdk.org/browse/JDK-4164323) | Applet の BeanInfo で、読み取り専用のプロパティまで bound として報告される。JApplet の階層のうち Applet を直接調べた。 | Applet 自身の読み取り専用アクセサーに継承した変更通知の有無を適用しない。子クラス独自の変更可能なプロパティは維持し、[回帰試験](../tests/fixtures/AppletPropertyProbe.java)を Java 8・11・17・21・25 で実行した。 |
| [JDK-6357406](https://bugs.openjdk.org/browse/JDK-6357406) | 整数座標を中心とする楕円で半径 0.1～10 の 100 通り中、OpenJDK は 17 通り、旧 unjw は 95 通りで輪郭が非対称。 | 整数中心の小さい楕円は中心からの距離を丸めて反転し、全 100 例と Area に変換した 11 例で対称性を確認した。 |
| [JDK-6632862](https://bugs.openjdk.org/browse/JDK-6632862) | 大きく異方拡大した曲線の塗りと細い輪郭の間に穴が開く。行と列の走査で OpenJDK は 304、旧 unjw は 4 か所。 | アンチエイリアス無効で細い線をデバイス画素に合わせ、同じ変換行列と線幅で穴が 0 になった。 |
| [JDK-6349627](https://bugs.openjdk.org/browse/JDK-6349627) | 同じ 4 成分の画像同士で drawImage したとき、最後の成分が 0x50 から 0 になる。 | 不透明で同一の 8 ビット CMYK モデル間の等倍転送で元の成分を保持する。Java 8・11・17・21・25 設定で確認した。 |
| [JDK-8226923](https://bugs.openjdk.org/browse/JDK-8226923) | 不透明 CMYK の黒を同一カラーモデルの画像に塗ると、RGB 経由で K が 255 から 0 になる。 | 同一の 8 ビット 4 成分モデルを使う Paint の全面被覆部分では元の成分値を転送する。[CmykTransferProbe](../tests/fixtures/CmykTransferProbe.java) で Src と既定の合成を確認した。 |
| [JDK-8392776](https://bugs.openjdk.org/browse/JDK-8392776) | フォントの縦倍率だけを変えると横方向の文字送りが大きく変動する。 | 縦だけの拡縮では元のサイズで横方向の送りを計算する。[文字位置試験](../tests/fixtures/RotatedGlyphProbe.java) |
| [JDK-8154352](https://bugs.openjdk.org/browse/JDK-8154352) | PNG の読み込みで出力先の画像形式が合わないと IllegalArgumentException が発生する。 | 読み込みに適合しない出力先は IIOException で拒否する。画像が変更されず、リーダーを再利用できることも[検査](../tests/fixtures/ImageDestinationErrorProbe.java)した。 |
| [JDK-4220611](https://bugs.openjdk.org/browse/JDK-4220611) | RenderingHints.equals が派生クラスの公開するマップと異なる内部領域を比較する。 | 比較相手の Map 実装を通して項目を調べる。[別のマップに委譲する派生クラスの試験](../tests/fixtures/RenderingHintsEqualityProbe.java) |
| [JDK-6588409](https://bugs.openjdk.org/browse/JDK-6588409) | 同じ画素配置の ComponentSampleModel とサブクラスが等しいのにハッシュ値が異なる。 | PixelInterleavedSampleModel と BandedSampleModel のハッシュ値からクラス固有の符号を取り除く。[等価性試験](../tests/fixtures/ImageModelProbe.java) |
| [JDK-4975118](https://bugs.openjdk.org/browse/JDK-4975118) | AffineTransformOp.filter で出力先を省略し不透明画像を補間すると透過対応に変わる。 | 出力先の自動生成時に元のカラーモデルを指定する。パレット画像は色を補間し、明示した出力先は保持する。[画像モデル試験](../tests/fixtures/ImageModelProbe.java) |
| [JDK-6446641](https://bugs.openjdk.org/browse/JDK-6446641) | CardLayout の表示中の部品を別の親に移すと非表示の状態が残る。 | 表示中のカードを別の親へ付け替える場合に表示状態を復元する。単独の削除は従来の動作を保つ。[カード試験](../tests/fixtures/CardRemovalProbe.java) |
| [JDK-4790286](https://bugs.openjdk.org/browse/JDK-4790286) | drawImage の両端に整数の最小値と最大値を指定すると幅の差があふれ、描画されない。 | 幅と高さの差が 32 ビットに収まらない場合は符号を復元し、転送先の可視範囲で逆変換する。[転送試験](../tests/fixtures/ImageRangeProbe.java) |
| [JDK-8155814](https://bugs.openjdk.org/browse/JDK-8155814) | 白一色の RGB 画像を標準のインデックス画像に転送すると白が fcfcfc になる。 | 白と完全一致するパレットの色を選択する。[転送試験](../tests/fixtures/ImageRangeProbe.java) |
| [JDK-8236451](https://bugs.openjdk.org/browse/JDK-8236451) | 90 度回転したフォントで配置した文字が同じ位置に重なる。 | 送りを横成分だけに縮めず、字形と終端の位置を両軸に変換する。[回転・せん断の試験](../tests/fixtures/RotatedGlyphProbe.java) |
| [JDK-6600934](https://bugs.openjdk.org/browse/JDK-6600934) | Rectangle2D の幅や高さが負でも点の追加や和集合に取り込まれる。 | 負の寸法がある矩形を無視し、ゼロ幅やゼロ高さの端点は残す。[境界試験](../tests/fixtures/NegativeExtentProbe.java) |
| [JDK-5015743](https://bugs.openjdk.org/browse/JDK-5015743) | 開始角が Float.MAX_VALUE などの場合、Arc2D の端点や曲線の制御点が重なり全円が潰れる。 | 開始角の格納値は保ち、端点とパスを計算する前に 360 度の剰余を取る。LargeArcProbe で巨大な正負の角度と全円の塗りを Java 8・11・17・21・25 で確認。Java 25 の ArcGeometryProbe も照合。 |
| [JDK-6349028](https://bugs.openjdk.org/browse/JDK-6349028) | BorderLayout.addLayoutComponent で同じ部品を中央から北へ移すと旧領域にも残る。 | 制約名の検証後、このレイアウトが管理する部品だけ旧領域から外す。単独のレイアウトの参照共有を保持し、Canvas とレイアウトの相互読み書きも確認。BorderConstraintProbe で相対制約への変更と無効名の拒否・削除を Java 8・11・17・21・25 で確認し、Java 25 の AwtLayoutSizeProbe も照合。 |
| [JDK-6508143](https://bugs.openjdk.org/browse/JDK-6508143) | 半透明 Photo YCC の PNG 保存で OpenJDK 25 は色が変わり、unjw はキャストに失敗。 | PNG の色変換でアルファを維持。ImageColorWriteProbe で Java 8・11・17・21・25 の ARGB を照合。報告の JPEG の Huffman 表例外は OpenJDK 25 では再現せず、TIFF はこの検証の対象外。 |
| [JDK-6508138](https://bugs.openjdk.org/browse/JDK-6508138) | Photo YCC の不透明画像の PNG・BMP 保存で OpenJDK 25 は色が変わり、unjw は配列のキャストに失敗。 | Photo YCC を sRGB に変換して保存。ImageColorWriteProbe で Java 8・11・17・21・25 の PNG・BMP 読み戻しを元画像の getRGB と照合した。 |
| [JDK-6508158](https://bugs.openjdk.org/browse/JDK-6508158) | 線形 RGB を PNG に保存して読み戻すと、成分が sRGB として扱われて暗くなる。 | バンド指定のない画像は getRGB で変換して保存。ImageColorWriteProbe で不透明 PNG・BMP と半透明 PNG を Java 8・11・17・21・25 で検証し、Java 25 で明示バンドの比較も実施。 |
| [JDK-8132669](https://bugs.openjdk.org/browse/JDK-8132669) | 親クラスの明示的 BeanInfo の hidden・expert・preferred が、子の @BeanProperty で false を指定しても残る。 | 子のアクセサーに注釈があればこの 3 属性を親と論理和にせず、子の値を採用。BeanPropertyOverrideProbe で親の記述も変化しないことを Java 11・17・21・25 で確認した。 |
| [JDK-8047070](https://bugs.openjdk.org/browse/JDK-8047070) | 非アンチエイリアスの細い楕円や角丸矩形で長辺の画素が欠ける。 | 細い輪郭と塗りつぶしを矩形の画素範囲で処理。GraphicsThinStrokeProbe で縦横と半透明の重複描画を Java 8・11・17・21・25 で検証し、Java 25 で楕円 1,600 通りも照合した。 |
| [JDK-4943139](https://bugs.openjdk.org/browse/JDK-4943139) | ConvolveOp が符号なし 16 ビットのグレー画素を負の値として計算し、ぼかした境界が元の色より明るくなった。 | 符号拡張は TYPE_SHORT に限定し、TYPE_USHORT は 0～65535 に収める。OpenJDK 25 と変更前の unjw で同じ明るい縁を再現し、[画像とラスターの畳み込み](../tests/fixtures/UnsignedConvolutionProbe.java)を 8・11・17・21・25 で確認した。 |
| [JDK-6489350](https://bugs.openjdk.org/browse/JDK-6489350) | CardLayout の最後のカードを削除すると次のカードとして同じ部品を再表示する。OpenJDK 25 と旧 unjw で表示回数が 2 回になった。 | ほかのカードがある場合だけ次を表示する。[最後のカードの削除](../tests/fixtures/CardRemovalProbe.java)を Java 8・11・17・21・25 で確認。 |
| [JDK-6201156](https://bugs.openjdk.org/browse/JDK-6201156) | 最上位の upFocusCycle() が既定のボタンではなく Frame にフォーカスを移す。OpenJDK 25 の Xvfb 試験と旧 unjw の分岐で確認。 | 最上位では Window の移動方針が返す既定の部品を使う。[ブラウザ試験](../tests/fixtures/BrowserFocus.java)で独自の移動順の先頭に戻ることを確認した。 |
| [JDK-6546715](https://bugs.openjdk.org/browse/JDK-6546715) | 利用側が setClip で用紙全体を指定すると、印刷可能領域の外にも描けた。 | JBS の評価に従って印刷可能領域を上限とし、元の余白を IPP 送信前に白に戻す。compare-awt-print.sh で縦・横向きの全画素を確認。 |
| [JDK-8267596](https://bugs.openjdk.org/browse/JDK-8267596) | 半透明で右上がりの45度線を50画素分引くと、不透明時の50画素に対して99画素が着色された。 | 45度線は半透明でも整数座標の経路で描き、両端を含む50画素のみ着色。GraphicsThinStrokeProbe で傾きの両方向とアルファ値を確認。 |
| [JDK-8220803](https://bugs.openjdk.org/browse/JDK-8220803) | Font.textRequiresLayout が古いハングルの末尾 U+11FF を範囲外とした。 | U+1100～U+11FF を両端を含めて扱う。HangulLayoutProbe で前後の範囲外も確認。 |
| [JDK-8221279](https://bugs.openjdk.org/browse/JDK-8221279) | 幅0.1の行に補助文字を収めようとすると nextOffset、nextLayout とも UTF-16 の1単位だけを消費した。 | 1文字も収まらない場合は文字境界まで進める。ForcedBreakProbe で補助文字、結合文字、開始位置のずれ、単語単位指定を確認。 |
| [JDK-8221536](https://bugs.openjdk.org/browse/JDK-8221536) | 3x³+7x²+5x+1 の重根 −1 を別々の近似値として返し、実根が3個になった。 | 共通の2のべき乗で29ビット以内の整数に変換可能な係数は判別式を厳密に評価し、重根を1回だけ返す。CubicRepeatedProbe で符号・倍率・配列の共用・近接する別解も確認。 |
| [JDK-4972154](https://bugs.openjdk.org/browse/JDK-4972154) | JPEGImageWriteParam が MODE_DISABLED を受理してしまう。OpenJDK 25 はモード 3 から 0 に変化し、旧 unjw の検査も GIF だけが対象だった。 | [ImageWriteParam の規定](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/javax/imageio/ImageWriteParam.html#setCompressionMode(int)) に合わせて状態変更前に UnsupportedOperationException を送出する。JpegCompressionModeProbe で初期状態・明示設定のモードと品質の保持、BMP とプログレッシブ設定への非干渉を Java 8・11・17・21・25 設定で確認した。 |
| [JDK-8137047](https://bugs.openjdk.org/browse/JDK-8137047) | Component.createVolatileImage が指定された描画能力を無視する。OpenJDK 25 の Xvfb で加速要求に非加速画像を返し、旧 unjw も引数を使わず 2 引数版に委譲していた。 | [API 契約](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/java/awt/Component.html#createVolatileImage(int,int,java.awt.ImageCapabilities)) に従い、作成可能な画像が要求を満たさなければ AWTException とした。BrowserPaintWheel でブラウザーの非加速画像作成と加速要求の拒否、ヘッドレスの null を確認した。 |
| [JDK-8235526](https://bugs.openjdk.org/browse/JDK-8235526) | GraphicsEnvironment のサブクラスでヘッドレス時に getCenterPoint と getMaximumWindowBounds が getDefaultScreenDevice を呼び出した。OpenJDK 25 と unjw で確認。 | 両メソッドの先頭でヘッドレス判定を行う。[VolatileImageProbe](../tests/fixtures/VolatileImageProbe.java) でデバイス取得より前に HeadlessException となることを Java 25 設定で確認。 |
| [JDK-8366745](https://bugs.openjdk.org/browse/JDK-8366745) | 未表示の Canvas.createBufferStrategy(2) がヘッドレス時に ClassCastException となる挙動を OpenJDK 25 と unjw の旧試験で確認。 | 複数バッファに必要な表示先がない場合は IllegalStateException とする。[VolatileImageProbe](../tests/fixtures/VolatileImageProbe.java) で 2 種のオーバーロードと単一バッファを確認。 |
| [JDK-8203812](https://bugs.openjdk.org/browse/JDK-8203812) | アプリ内の翻訳は ResourceBundle.getBundle で取得できるのに AccessibleState のサブクラス経由ではキーが返った。OpenJDK 25 と unjw で再現。 | 独自のリソースはサブクラスのローダーを明示して検索する。[AccessibleBundleProbe](../tests/fixtures/AccessibleBundleProbe.java) で地域別・言語別の翻訳と未知のキーへのフォールバックを Java 8・11・17・21・25 設定で確認。 |
| [JDK-4635589](https://bugs.openjdk.org/browse/JDK-4635589) | 親に追加した際の beanContext 変更通知中だけ getService が null になり、通知後は成功した。OpenJDK 25 と unjw で再現。 | サービスの初期化と子の登録を通知より先に行い、登録拒否時には代理も取り消す。[BeanContextParentProbe](../tests/fixtures/BeanContextParentProbe.java) で追加・解除・拒否を Java 8・11・17・21・25 設定で、既存の BeanContext 4 試験を 25 設定で確認。 |
| [JDK-8399252](https://bugs.openjdk.org/browse/JDK-8399252) | drawRenderableImage で描画側の平行移動 (2,1) まで画像の倍率 (2,3) で拡大され、OpenJDK 25 と unjw で (4,3) になった。 | 画像変換の後に描画側の座標変換を適用するようにした。[GraphicsImageOpsProbe](../tests/fixtures/GraphicsImageOpsProbe.java) で特異行列を含めて平行移動 (2,1) が保たれることを Java 25 設定で確認。 |
| [JDK-8149649](https://bugs.openjdk.org/browse/JDK-8149649) | 1 バイトの AIFF が奇数長のまま出力され、0 フレームで SSND を省いた入力も拒否された。OpenJDK 25 と修正前の unjw で確認。 | [AIFF 1.3](https://mmsp.ece.mcgill.ca/Documents/AudioFormats/AIFF/Docs/AIFF-1.3.pdf) に合わせてパディングを FORM 長のみに含め、COMM とデータの範囲を検査した。[回帰試験](../tests/fixtures/AiffChunkProbe.java)で奇数・偶数長、オフセット、空と切り詰めを Java 8・11・17・21・25 設定で確認。 |
| [JDK-8064678](https://bugs.openjdk.org/browse/JDK-8064678) | Introspector.getBeanInfo に同じ stopClass を指定しても毎回異なる BeanInfo を返した。 | [仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/java/beans/Introspector.html)に合わせて対象クラス・stopClass・フラグごとにキャッシュする。[回帰試験](../tests/fixtures/BeanInfoVariantProbe.java)で 9 通りの分離と個別・全体の消去を確認した。 |
| [JDK-6788456](https://bugs.openjdk.org/browse/JDK-6788456) | 4 ビットのパレット PNG で BitsPerSample に 4 が 3 個並んだ。 | 画素が保持するインデックス 1 個のビット深度を返す。透過パレットと他の色形式も試験した。 |
| [JDK-8229398](https://bugs.openjdk.org/browse/JDK-8229398) | PNG の標準メタデータの Alpha が nonpremultipled になった。 | 規定の nonpremultiplied を返す。RGBA・グレー＋アルファ・透過パレットと、透過なしの RGB を試験した。 |
| [JDK-8389631](https://bugs.openjdk.org/browse/JDK-8389631) | `MemorySegment` の 8 バイト要素で添字 ±2⁶¹ が先頭要素を指す。 | `getAtIndex` と `setAtIndex` は `IndexOutOfBoundsException` を送出し、先頭の値を変更しない。 |
| [JDK-8389627](https://bugs.openjdk.org/browse/JDK-8389627) | `MemorySegment.copy` の件数をバイト数に変換した結果が 0 や 8 にあふれ、コピーが成功する。 | 乗算前に上限を判定し、コピー先を変更せずに `IndexOutOfBoundsException` を送出する。 |
| [JDK-8389633](https://bugs.openjdk.org/browse/JDK-8389633) | `SegmentAllocator.allocateFrom` に 8 バイト要素を 2⁶¹ 個指定すると、空の領域を返す。 | 領域確保前に `IllegalArgumentException` を送出する。 |
| [JDK-8165199](https://bugs.openjdk.org/browse/JDK-8165199)、[JDK-8216407](https://bugs.openjdk.org/browse/JDK-8216407)、[JDK-8257635](https://bugs.openjdk.org/browse/JDK-8257635) | `UUID.fromString` が区切りのずれ、短縮形、正符号や全角数字を許し、入力の一部が失われることがある。 | ASCII の十六進数を 8-4-4-4-12 桁で指定する。大文字と小文字を受理し、形式違反は `IllegalArgumentException` とする。以前通っていた `1-2-3-4-5` などは拒否する。 |
| [JDK-8199396](https://bugs.openjdk.org/browse/JDK-8199396) | IPv6 のスコープ ID にハイフンを含む `http://[fe80::1%p2p-p2p-24]/` を `URI.create` が拒否する。 | ハイフンを含むホスト名を保持する。 |
| [JDK-8199095](https://bugs.openjdk.org/browse/JDK-8199095) | `Instant.until` の最終的なマイクロ秒数が long に収まっても、途中の乗算で例外が起こる。 | 秒以下の差を含めて広い整数で計算し、指定単位に変換してから範囲を検査する。 |
| [JDK-8390157](https://bugs.openjdk.org/browse/JDK-8390157) | 自然順序の `PriorityQueue` に、比較できない要素を 1 個だけ持つコレクションを渡すと構築できてしまう。 | 要素が 1 個でも `Comparable` を検査し、実装していなければ `ClassCastException` を送出する。 |
| [JDK-8394579](https://bugs.openjdk.org/browse/JDK-8394579) | 後読み `(?<=\x{1F600})<` が絵文字直後の `<` に一致しない。 | エスケープを解釈した後の補助文字も 1 コードポイントとして数える。 |
| [JDK-8396961](https://bugs.openjdk.org/browse/JDK-8396961)、[JDK-8394894](https://bugs.openjdk.org/browse/JDK-8394894) | `ab\u0301` の b と結合記号の間を `\b{g}` が境界と判定する。検索領域を b から始めても起きる。 | Java 17 以降で、検索位置と可視範囲に基づいて書記素境界を判定する。 |
| [JDK-8394801](https://bugs.openjdk.org/browse/JDK-8394801) | `\X` が U+11720、U+11721 を直前の a と同じ書記素にまとめる。 | Java 21・25 の書記素データで両文字を Other として扱う。 |
| [JDK-8384137](https://bugs.openjdk.org/browse/JDK-8384137) | Java 21 以降の既定の `\b` が漢字と結合記号の間に単語境界を作る。 | 結合記号の基底文字にも同じ ASCII 単語判定を適用する。 |
| [JDK-6920138](https://bugs.openjdk.org/browse/JDK-6920138) | `http://h/path/to?q#frag` に対し `resolve("")` が末尾のファイル名とクエリーを失う。 | 空参照ではパスとクエリーを保持し、フラグメントを除く。`?new` だけを指定した場合もパスを保持する。 |
| [JDK-6523089](https://bugs.openjdk.org/browse/JDK-6523089) | `/path/to` から `/path/to/next` を相対化すると `next` になり、再解決で `/path/next` に変わる。 | 末尾がスラッシュでない基準パスの最終要素を相対参照に残し、`to/next` を返す。 |
| [JDK-8051632](https://bugs.openjdk.org/browse/JDK-8051632) | `%4A` と `%4a` の表記の違いで共通パスの検出に失敗する。 | エスケープ内の十六進数字のみ大文字と小文字を同一視し、エスケープされた区切りを保持する。 |
| [JDK-8022748](https://bugs.openjdk.org/browse/JDK-8022748)、[JDK-8149517](https://bugs.openjdk.org/browse/JDK-8149517) | 先頭要素にコロンを含む相対パス `a:b` が、組み立て時や相対化後の再読込で絶対 URI に変わる。 | パスとして与えた場合と相対化の結果には `./` を補う。文字列 `a:b` を直接解析した場合は従来どおりスキームを認識する。 |
| [JDK-8140634](https://bugs.openjdk.org/browse/JDK-8140634) | `getSchemeSpecificPart()` が `custom:a%20[b%20c]%20d` の角括弧内の空白を復元しない。 | IPv6 ホストのスコープを保護する範囲を限定し、他の角括弧内はデコードする。 |
| [JDK-6587780](https://bugs.openjdk.org/browse/JDK-6587780) | `normalize()` が `http://h/a//b` の空のパス要素を削除し、異なるリソースを指す。 | 連続するスラッシュを保持し、`..` は直前の空要素も 1 要素として取り除く。 |
| [JDK-8401039](https://bugs.openjdk.org/browse/JDK-8401039) | `ArrayList.subList().addAll()` が追加元の事前の件数を使い、追加中に件数が変わるとビューの範囲がずれる。 | 追加前後の元のリストのサイズ差を親ビューまで反映し、実際の変更有無を返す。試験では `size()` と `toArray()` の間の件数変化を模擬した。 |
| [JDK-8292689](https://bugs.openjdk.org/browse/JDK-8292689) | StAX の `XMLEvent.writeAsEncodedUnicode` が属性値の `&`、`<`、引用符をそのまま出力し、XML を読み直せなくなる。 | [属性と名前空間宣言](../tests/fixtures/StaxAttributeEscapeProbe.java)の値をエスケープする。タブ、改行、復帰は再読込時の空白の正規化を避けるため文字参照にする。 |
| [JDK-8401065](https://bugs.openjdk.org/browse/JDK-8401065) | 元の `ArrayList` を変更した後、古い部分リストの `replaceAll` が対象外の要素まで上書きする。 | 書き換え前に変更を検出する。空の `addAll`、自分自身との `equals`、入れ子の `subList` でも `ConcurrentModificationException` を送出する。 |
| [JDK-8392476](https://bugs.openjdk.org/browse/JDK-8392476) | 補助文字と単独の上位サロゲートが混在すると `String.CASE_INSENSITIVE_ORDER` で比較結果の推移律が崩れる。 | Java 17 以降の補助文字比較では、両方の文字列をそれぞれコードポイントの先頭から読み、消費済みの上位サロゲートを再利用しない。 |
| [JDK-8324779](https://bugs.openjdk.org/browse/JDK-8324779) | `MessageFormat` の choice パターンで引用した `'{0}'` が引数に置換され、引用した `'{'` が構文エラーになる。 | 入れ子の書式の解析時にも引用された開き波括弧をリテラルとして扱う。 |
| [JDK-8057170](https://bugs.openjdk.org/browse/JDK-8057170) | `DecimalFormat` が短い十進表記で計算を打ち切り、`double` の 1.26 を小数 2 桁に切り上げても 1.26 になる。 | 方向を指定した丸めと `UNNECESSARY` で実際の浮動小数点値の端数を調べる。切り上げの例は 1.27 になる。 |
| [JDK-8066560](https://bugs.openjdk.org/browse/JDK-8066560) | `String.format(Locale.US, "%.2f", 12.225)` が短い十進表記に丸めた後にもう一度丸めて 12.23 になる。 | `%f`、`%e`、`%g` でちょうど中間に見える場合は元の値も調べる。例の値は境界を下回るため 12.22 になる。 |
| [JDK-8400249](https://bugs.openjdk.org/browse/JDK-8400249) | `SortedMap.reversed()` のキー・値・エントリーのビューが走査順を報告しない。 | 通常とシーケンス付きの各ビューの `Spliterator` に `ORDERED` を設定する。 |
| [JDK-8399750](https://bugs.openjdk.org/browse/JDK-8399750) | `LinkedHashSet.reversed()` が `ORDERED` を報告せず、並列ストリームで先頭要素が保証されない。 | `ORDERED` と `DISTINCT` を報告し、逆順の先頭を保持する。 |
| [JDK-8380952](https://bugs.openjdk.org/browse/JDK-8380952) | `List.of(...).reversed().subList(...)` で `RandomAccess` が失われる。 | 元の部分リストがランダムアクセスに対応していれば逆順ビューにも反映する。 |
| [JDK-8328821](https://bugs.openjdk.org/browse/JDK-8328821) | `Map.of().entrySet().clear()` がそのまま終了する。 | 不変マップの各ビューで、変更が発生しない場合も変更操作を `UnsupportedOperationException` で拒否する。 |
| [JDK-8051860](https://bugs.openjdk.org/browse/JDK-8051860) | `PrintWriter` が出力先のエラー状態だけを返し、自身の `setError()` を無視する。 | 自身と出力先のいずれかにエラーがあれば `checkError()` が真を返す。 |
| [JDK-4799358](https://bugs.openjdk.org/browse/JDK-4799358) | 閉じた `BufferedOutputStream` への少量の書き込みが成功し、データが失われる。 | 1 バイトでも配列でも `IOException` を送出する。 |
| [JDK-8350647](https://bugs.openjdk.org/browse/JDK-8350647) | ZIP のヘッダー書き込みに失敗した後もエントリーに書き込める。 | ヘッダーの出力成功後にエントリーを有効にする。先頭バイトの出力に失敗した場合は同名で再試行できる。 |
| [JDK-8366032](https://bugs.openjdk.org/browse/JDK-8366032) | `DeflaterOutputStream.finish()` が出力に失敗すると内部の圧縮器を解放してしまう。 | 内部で生成した圧縮器は `close()` で解放する。 |
| [JDK-8364755](https://bugs.openjdk.org/browse/JDK-8364755) | `DeflaterOutputStream.close()` が失敗すると以後の書き込みで `IllegalStateException` が発生する。 | 閉じたストリームへの書き込みは `IOException` で拒否する。 |
| [JDK-8230343](https://bugs.openjdk.org/browse/JDK-8230343) | `LineNumberReader` の一括読みが CR で終わると、続く 1 文字読みが LF を飛ばす。 | LF を返し、CRLF を 1 行として数える。 |
| [JDK-8230344](https://bugs.openjdk.org/browse/JDK-8230344) | 1 文字読みで CR を改行に変換した後、一括読みや `skip()` が続く LF を 1 文字として扱う。 | 変換済みの改行に属する LF を読み飛ばす。 |
| [JDK-8230345](https://bugs.openjdk.org/browse/JDK-8230345) | 読み飛ばす LF しかバッファーに残っておらず、入力元も準備できていないのに `ready()` が真になる。 | 読み飛ばしを考慮して偽を返す。 |
| [JDK-8398017](https://bugs.openjdk.org/browse/JDK-8398017) | `glob:**.csv` が改行を含むファイル名に一致しない。 | glob の `**` は改行も含めて照合する。 |
| [JDK-8199412](https://bugs.openjdk.org/browse/JDK-8199412) | `BASIC_ISO_DATE`、ハイフン、`ISO_LOCAL_TIME` を連結した書式で `20180302-17:45:21` を解析できない。 | 連結時も日付を 8 桁で扱い、区切りと負のオフセットを区別する。 |
| [JDK-8298117](https://bugs.openjdk.org/browse/JDK-8298117) | `CachedRowSet` が列ラベルで検索できず、別の列の名前と同じ場合は誤った列を返す。 | 大文字小文字を区別せず列ラベルを先に検索し、該当しなければ列名で検索する。 |
| [JDK-8263453](https://bugs.openjdk.org/browse/JDK-8263453) | `updateObject` で DECIMAL 列に指定した小数桁数が反映されない。 | `BigDecimal.setScale` の戻り値を保存する。 |
| [JDK-8200790](https://bugs.openjdk.org/browse/JDK-8200790) | 同じ問題で NUMERIC 列の末尾の 0 を減らせない。 | 同じ修正で指定した桁数に合わせる。 |
| [JDK-8139944](https://bugs.openjdk.org/browse/JDK-8139944) | 長さ 0 の `SerialBlob` に `getBytes(1, 0)` を呼ぶと例外になる。 | 先頭からの読み出しには空の配列を返す。不正な位置と解放後のアクセスは拒否する。 |
| [JDK-8222249](https://bugs.openjdk.org/browse/JDK-8222249) | `java.sql.Date.valueOf("2019-02-30")` が 3 月に繰り上がる。 | ユリウス暦とグレゴリオ暦のうるう年を考慮して月の日数を検査し、不正な日付に `IllegalArgumentException` を送出する。 |
| [JDK-6995236](https://bugs.openjdk.org/browse/JDK-6995236) | `java.sql.Date.valueOf("0000-01-01")` が成功する。 | JDBC の日付文字列の年が 0000 なら拒否する。 |
| [JDK-8186879](https://bugs.openjdk.org/browse/JDK-8186879) | `java.sql.Date` の 5 桁の年が文字列化で欠落する。 | 年を最低 4 桁とし、上位の桁も表示する。 |
| [JDK-8269590](https://bugs.openjdk.org/browse/JDK-8269590) | 紀元前の `LocalDate` から生成した `java.sql.Date` の文字列で年が正しく表示されない。 | 負の年は符号と絶対値を分け、年 −1 を `-0001` と表示する。 |
| [JDK-8068957](https://bugs.openjdk.org/browse/JDK-8068957) | `java.sql.Date.valueOf(LocalDate.MIN)` などでミリ秒があふれ、別の年になる。 | 表現範囲を超える変換に `IllegalArgumentException` を送出する。 |
| [JDK-8068959](https://bugs.openjdk.org/browse/JDK-8068959) | `Timestamp.valueOf(LocalDateTime.MIN)` などでも同じ問題が起きる。 | `Timestamp` でも変換後の年を検査してオーバーフローを拒否する。 |
| [JDK-6531667](https://bugs.openjdk.org/browse/JDK-6531667) | `Point2D` の座標が +0.0 と −0.0 の場合、等しい点のハッシュ値が異なる。 | 両方のゼロを同じ値として比較し、同じハッシュ値を返す。 |
| [JDK-6180814](https://bugs.openjdk.org/browse/JDK-6180814) | NaN を含む `Point2D` が自分自身と等しくならない。 | 同じ座標の NaN 同士を等しく扱い、もう一方の座標も比較する。 |
| [JDK-4896124](https://bugs.openjdk.org/browse/JDK-4896124) | 異なる位置にある長さ 0 の線分同士を `Line2D.linesIntersect` が交差と判定する。 | 座標の範囲が離れていれば偽を返し、同一点なら真を返す。 |
| [JDK-6457965](https://bugs.openjdk.org/browse/JDK-6457965) | 離れた 2 線分でも浮動小数点の丸めにより向きの判定が 0 になり、交差と判定する。 | 向きを調べる前に X 軸と Y 軸への投影範囲が重なるかを確認する。 |
| [JDK-8332319](https://bugs.openjdk.org/browse/JDK-8332319) | `AffineTransform.toString()` の丸め処理で `Double.MAX_VALUE` が `Infinity` になる。 | 丸める精度よりも浮動小数点の刻み幅が大きい値は直接文字列化する。 |
| [JDK-8217944](https://bugs.openjdk.org/browse/JDK-8217944) | `URLConnection.getFileNameMap()` が `test.html?key=value.txt` のクエリを拡張子判定に使う。 | 最初の `?` または `#` より前のファイル名から MIME タイプを判定する。 |
| [JDK-7146402](https://bugs.openjdk.org/browse/JDK-7146402) | `URL` の複数引数のコンストラクターで `/x?a?b` のパスが `/x?a` になる。 | 最初の `?` で分割し、クエリ内の `?` を保持する。旧形式の `URLStreamHandler.setURL` でも同様に扱う。 |
| [JDK-8162518](https://bugs.openjdk.org/browse/JDK-8162518) | `Paths.get` に非 ASCII 文字を直接含む `file:///` URI を渡すと `Bad escape` になる。 | Unicode とパーセント符号化が混在したパスを一度だけ復号する。NUL、クエリ、フラグメントは引き続き拒否する。 |
| [JDK-8386704](https://bugs.openjdk.org/browse/JDK-8386704) | 空白とアクセント付き文字を含む ZIP ファイル名で、マウント後の `Path.toUri()` からパスを復元できない。 | 同じファイル URI の修正により、ルートと各エントリーの URI から元のマウントのパスを取得できる。 |
| [JDK-8314561](https://bugs.openjdk.org/browse/JDK-8314561) | ZIP 内のパスと通常のファイルのパスを `compareTo` で比較すると `ProviderMismatchException` になる。 | プロバイダーが異なる比較では `ClassCastException` を送出する。`resolve` の例外は変更しない。 |
| [JDK-8311079](https://bugs.openjdk.org/browse/JDK-8311079) | ZIP 内の名前に含まれるバックスラッシュを `getPath` が区切りとして扱い、元のファイルを読み出せない。 | ZIP の区切りを `/` とし、バックスラッシュを名前の一部として保持する。 |
| [JDK-8241949](https://bugs.openjdk.org/browse/JDK-8241949) | ZIP 内の既存ファイルを `WRITE` で開くだけでサイズが 0 になり、内容が失われる。 | `TRUNCATE_EXISTING` がなければ内容を保持する。通常は先頭、`APPEND` なら末尾から書き込む。 |
| [JDK-8398573](https://bugs.openjdk.org/browse/JDK-8398573) | 同じパスがファイルとディレクトリを兼ねる ZIP をマウントできる。 | 子エントリーから暗黙に生じるディレクトリも含めて衝突を検査し、マウント時に `ZipException` を送出する。`ZipFile` による読み出しには影響しない。 |
| [JDK-7118416](https://bugs.openjdk.org/browse/JDK-7118416) | `Formatter` の生成時とは異なるロケールで `Formattable` を出力すると、出力先の `IOException` が呼び出し元に記録されない。 | 一時的なフォーマッターで発生した最後の書き込みエラーを元の `ioException()` から取得できる。 |
| [JDK-4962223](https://bugs.openjdk.org/browse/JDK-4962223) | `Calendar.Builder` で仏暦を指定しても `getMaximum(YEAR)` が西暦と同じ 292278994 を返す。 | 仏暦の年の上限に 543 を加える。unjw で別途確認した `Calendar.getInstance` の暦選択も修正し、タイの `th-TH` で仏暦を選択する。 |
| [JDK-4820932](https://bugs.openjdk.org/browse/JDK-4820932) | `SimpleDateFormat` の `yyyyMMddHH.mmss'0'` などで直前の数値フィールドが引用した数字まで読み込む。 | 次のリテラルが数字で始まる場合は数値の読み取りを指定幅に制限する。 |
| [JDK-8071862](https://bugs.openjdk.org/browse/JDK-8071862) | リトアニア語の `Collator` で `yi` と `iy` の比較結果と照合キーの比較結果の符号が逆になる。 | 一次の重みが同じときは照合キーと同じ順序で後続の重みを比較する。 |
| [JDK-6628916](https://bugs.openjdk.org/browse/JDK-6628916) | `CollationElementIterator` で未定義文字やサロゲートペアを逆方向にたどると順方向と異なる要素が返る。 | 順方向で使った照合要素を逆順に返す。 |
| [JDK-8259896](https://bugs.openjdk.org/browse/JDK-8259896) | MIME Base64 の末尾の 2 個の `=` の間に改行があると復号に失敗する。 | MIME 形式ではパディングの途中でもアルファベット外の文字を無視する。2 個目の `=` の欠落やデータ文字の混入は拒否する。 |
| [JDK-8178116](https://bugs.openjdk.org/browse/JDK-8178116) | `Scanner.findWithinHorizon("a*", 0)` を繰り返すと同じ位置の空一致が返り続ける。 | 同じパターンの連続検索では直前の空一致を飛ばす。別のパターンへの切り替えでは現在位置を維持する。 |
| [JDK-8390449](https://bugs.openjdk.org/browse/JDK-8390449) | `Matcher.usePattern` 後に `start(0)` と `end(0)` が引数なしの位置と一致しない。 | グループ 0 の位置は直前の一致範囲を保ち、`group(0)` は次の照合まで null を返す。 |
| [JDK-8217977](https://bugs.openjdk.org/browse/JDK-8217977) | 末尾の上位サロゲート単体に一致した後、下位サロゲートの追加で一致が失われ得るのに `requireEnd()` が false になる。 | ペアにすると一致しない場合があれば true を返す。 |
| [JDK-8217501](https://bugs.openjdk.org/browse/JDK-8217501) | 補助文字の上位サロゲートだけを入力すると `lookingAt()` と `matches()` の失敗後に `hitEnd()` が false になる。 | 下位サロゲートを補って一致し得る場合に終端到達を記録する。 |
| [JDK-8191916](https://bugs.openjdk.org/browse/JDK-8191916) | `split("")` が補助文字の上位・下位サロゲートを別々の要素にする。 | ペアの途中にある長さ 0 の区切りを分割数に数えず読み飛ばす。 |
| [JDK-8035042](https://bugs.openjdk.org/browse/JDK-8035042) | `\z` が入力末尾に一致しても `requireEnd()` が false になる。 | 一致位置が入力末尾に依存することを記録する。 |
| [JDK-8033663](https://bugs.openjdk.org/browse/JDK-8033663) | `COMMENTS` モードで `#` のコメントを終えた Unicode 改行文字がパターンに残る。 | U+0085、U+2028、U+2029 をコメントの終端として消費し、`UNIX_LINES` では LF のみでコメントを終える。 |
| [JDK-8354799](https://bugs.openjdk.org/browse/JDK-8354799) | `ZipInputStream` で空の STORED エントリーを読み終えるとき、不正な CRC を見逃す。 | 空データの CRC は 0 と照合し、不一致なら `read` や `closeEntry` で `ZipException` を送出する。 |
| [JDK-8397575](https://bugs.openjdk.org/browse/JDK-8397575) | `ZipOutputStream` が 1901-12-13T20:45:51Z を 32 ビットの Unix 秒で書き、再読込で別の日時になる。 | 32 ビット秒の範囲外では NTFS 拡張フィールドを使い、未指定の時刻は未設定のまま読む。 |
| [JDK-6910466](https://bugs.openjdk.org/browse/JDK-6910466) | `JarOutputStream` にバージョンのないマニフェストを渡すとメイン属性が消える。 | メイン属性があり、`Manifest-Version` と `Signature-Version` が両方ない場合に、出力時だけ `Manifest-Version: 1.0` を補う。 |
| [JDK-8358143](https://bugs.openjdk.org/browse/JDK-8358143) | 件数を指定しない `Random.ints()` などが `Long.MAX_VALUE` を正確な要素数として返す。 | 件数の指定がないときは `SIZED` と `SUBSIZED` を付けず、`getExactSizeIfKnown()` は −1 を返す。 |
| [JDK-6394757](https://bugs.openjdk.org/browse/JDK-6394757) | 大文字小文字を区別しない `TreeSet` の `removeAll` が、引数のリストの長さにより異なる結果を返す。 | ソート済み集合では引数の `contains` を使って削除対象を判定する。 |
| [JDK-6250140](https://bugs.openjdk.org/browse/JDK-6250140) | 自然順の `TreeSet` で、集合より短いリストに null があると `removeAll` が例外になる。 | 集合の各要素がリストに含まれるかを調べ、null を比較器に渡さない。 |
| [JDK-8244572](https://bugs.openjdk.org/browse/JDK-8244572) | キーの比較方法が異なる `HashMap` と `TreeMap` の比較で、`equals` がエントリー集合の比較と食い違う。 | 受け手の `entrySet().equals` に従って判定する。 |
| [JDK-6588783](https://bugs.openjdk.org/browse/JDK-6588783) | `IdentityHashMap.keySet().removeAll` が値の等しい別のオブジェクトを指定してもキーを削除する。 | 引数の要素と同一の参照を持つキーのみを削除する。[比較試験](../tests/fixtures/IdentityHashMapProbe.java) では OpenJDK 8・11・17・21・25 と unjw の期待値を分ける。 |
| [JDK-8393186](https://bugs.openjdk.org/browse/JDK-8393186) | 逆順の `SortedSet` で `headSet(3).tailSet(4)` が 6、5、4 を返す。 | 入れ子の `tailSet` でも開始位置を適用し、元の範囲内の 4 だけを返す。 |
| [JDK-5102290](https://bugs.openjdk.org/browse/JDK-5102290) | `Properties.storeToXML` が改ページ文字を含む値を XML 1.0 の文書に出力する。 | キー・値・コメントに XML 1.0 で表せない文字があれば、出力前に `IOException` を送出する。文字コードで直接表せない補助文字はコードポイント単位で数値参照にする。 |
| [JDK-4742399](https://bugs.openjdk.org/browse/JDK-4742399) | ログの `XMLFormatter` がメッセージ中の制御文字を出力し、XML が不正になる。 | XML 1.0 で使えない文字を U+FFFD に置換し、タブ・改行・正しいサロゲートペアを保持する。 |
| [JDK-8264876](https://bugs.openjdk.org/browse/JDK-8264876) | `newDurationYearMonth("P1Y").getXMLSchemaType()` が月の省略により `IllegalStateException` になる。 | 年月・日時の各専用ファクトリーが指定した型を保持し、省略したフィールドは未設定のまま型を返す。 |
| [JDK-8359859](https://bugs.openjdk.org/browse/JDK-8359859) | 日曜始まりの週で 2020 年 1 月 4 日から `roll(DAY_OF_WEEK, 1)` を行うと前年の 12 月 29 日になる。 | 同じ週の指定曜日が別の年になる場合は年内で最も近い同じ曜日を選び、この例では 1 月 5 日にする。 |
| [JDK-6609416](https://bugs.openjdk.org/browse/JDK-6609416) | 月曜始まり・第 1 週の最小日数 4 の厳密モードで、2004 年の第 1 週を指定すると例外になる。 | 週番号を使う場合は週の所属年で検証し、2004 年第 1 週の月曜を 2003 年 12 月 29 日とする。存在しない第 53 週は拒否する。 |
| [JDK-8065557](https://bugs.openjdk.org/browse/JDK-8065557) | 和暦の `GGGGG.yy.MM.dd` で `H.10.11.12` を平成 110 年として解析しようとして失敗する。 | 和暦の 2 桁の元号年は元年を起点に展開し、平成 10 年として読む。 |
| [JDK-8307863](https://bugs.openjdk.org/browse/JDK-8307863) | `PrintStream.println(String)` がサブクラスの引数なし `println()` を呼ばない。 | 文字列・数値・文字配列などの出力後にオーバーライドした改行処理を呼ぶ。 |
| [JDK-8378469](https://bugs.openjdk.org/browse/JDK-8378469) | Java 25 の `RandomAccessFile.readLine()` がサブクラスの `read()` を経由しない。 | 行の読み取りと CR 直後の先読みの両方で `read()` を呼ぶ。 |
| [JDK-7093345](https://bugs.openjdk.org/browse/JDK-7093345) | `BufferedWriter.flush()` で報告済みの文字変換エラーが、同じバッファーの再送で `close()` 時に再発する。 | 変換に失敗したバッファーは再送せず、最初の例外を呼び出し元に伝える。 |
| [JDK-8393526](https://bugs.openjdk.org/browse/JDK-8393526) | プロキシのインターフェース数が負のとき、`ObjectInputStream` が配列長の例外を送出する。unjw は単独の記述子では未対応の例外になっていた。 | 単独の記述子もオブジェクト内の記述子も、配列確保前に `StreamCorruptedException` で拒否する。 |
| [JDK-4744247](https://bugs.openjdk.org/browse/JDK-4744247) | `InputStreamReader` が入力終了時に指定されたデコーダーの `flush` を呼ばず、末尾の文字を失う。 | 最終デコード後に `flush` し、出力先に収まらなかった文字は次の読み取りで返す。 |
| [JDK-6969285](https://bugs.openjdk.org/browse/JDK-6969285) | UTF-16 の BOM でリトルエンディアンと判定した後、EOF を経て追記された文字のバイト順が逆になる。 | 同じストリームの読み取りを再開するときに判定済みのバイト順を保持する。 |
| [JDK-6636793](https://bugs.openjdk.org/browse/JDK-6636793) | `x-ISO-2022-CN-CNS` と `x-ISO-2022-CN-GB` が置換バイトとして `?` 以外を拒否する。 | `isLegalReplacement` はデコードできるかを検査し、ASCII の A を受け入れ、途中で切れたエスケープを拒否する。 |
| [JDK-8266013](https://bugs.openjdk.org/browse/JDK-8266013) | ISO-2022-KR や IBM930 で全角空白に続く変換不能文字の置換バイトが 2 バイト文字の一部として読まれる。 | 置換前に必要なシフト制御を出力し、後続文字も正しく復号できるようにする。 |
| [JDK-6824785](https://bugs.openjdk.org/browse/JDK-6824785) | `x-eucJP-Open` の `FC FB` を「げ」として復号する。 | [JIS X 0208 対応表](https://encoding.spec.whatwg.org/index-jis0208.txt)の位置 8644 に従い U+FFE2「￢」に対応させ、「げ」は `A4 B2` のままにする。 |
| [JDK-8305734](https://bugs.openjdk.org/browse/JDK-8305734) | `BitSet` の添字 `Integer.MAX_VALUE` にビットを立てると、先頭付近の範囲を `get` しても空になる。 | 長さ 2³¹ を符号なしで比較し、指定範囲内のビットだけを返す。 |
| [JDK-7069177](https://bugs.openjdk.org/browse/JDK-7069177) | `URLConnection.guessContentTypeFromStream` が RIFF 形式の AVI も WAV と判定する。 | 先頭の `RIFF` と位置 8 の `WAVE` の両方を確認する。 |
| [JDK-8392515](https://bugs.openjdk.org/browse/JDK-8392515) | `MethodHandles.insertCoordinates` が参照型の座標に `null` を束縛できる。 | 束縛する値に `null` が含まれる場合は生成時に `NullPointerException` を送出する。 |
| [JDK-8392520](https://bugs.openjdk.org/browse/JDK-8392520) | 座標数と同じ位置で空の `filterCoordinates`・`insertCoordinates` や戻り値が `void` の `collectCoordinates` が失敗する。 | 既存の座標を消費しない場合は末尾位置を許可する。 |
| [JDK-8392513](https://bugs.openjdk.org/browse/JDK-8392513) | `filterCoordinates` に渡した間接的なフィルターからチェック例外がそのまま伝わる。 | 呼び出し元の配列を変更せず、チェック例外は原因を保持した `IllegalStateException` に包む。 |
| [JDK-6886792](https://bugs.openjdk.org/browse/JDK-6886792) | 不透明な `IndexColorModel` で `getDataElements(int[], int, Object)` に赤を渡すと黒のインデックスになる。 | RGB を保持したまま不透明のアルファ値を付加してパレットを検索する。 |
| [JDK-8047708](https://bugs.openjdk.org/browse/JDK-8047708) | RGB の後に空きがある `ComponentSampleModel` を幅 10 から 16 に変更すると、画素間隔が 4 から 3 に縮む。 | [互換モデルの仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/java/awt/image/ComponentSampleModel.html)に従い画素間隔 4 を保持し、行間隔を 64 にする。 |
| [JDK-6193686](https://bugs.openjdk.org/browse/JDK-6193686) | `ComponentColorModel` の 32 ビット RGB を正規化すると 0 除算で `NaN` や無限大になる。 | [色成分の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/java/awt/image/ComponentColorModel.html)に従って符号なしで扱い、64 ビットのシフトで最大値を求める。逆変換でも上位ビットを保持する。 |
| [JDK-8214261](https://bugs.openjdk.org/browse/JDK-8214261) | 同じ原因で 32 ビットのグレースケールの `0x40000000` が正の無限大になる。 | 正規化すると 0.25 になり、白の 1.0 は `0xffffffff` に戻る。 |
| [JDK-8073197](https://bugs.openjdk.org/browse/JDK-8073197) | 32 ビット PCM のバイト順を変えると、単精度浮動小数点数への変換で下位ビットが失われる。 | チャンネル数が同じでバイト順だけが変わるときは、サンプル単位でバイトを反転する。 |
| [JDK-8077003](https://bugs.openjdk.org/browse/JDK-8077003) | `add(int)` と `add(Integer)` があると、`Integer` を渡した `java.beans.Statement.execute()` が `NoSuchMethodException` を送出する。 | ボックス化後の型が同じ候補では、アンボクシングが不要な `add(Integer)` を優先する。 |
| [JDK-8189790](https://bugs.openjdk.org/browse/JDK-8189790) | 同じ原因で `java.beans.Expression.getValue()` もプリミティブ型とラッパー型のオーバーロードを選べない。 | ラッパー型の候補があればその戻り値を取得できる。プリミティブ型だけの場合も引き続き呼び出せる。 |
| [JDK-8392965](https://bugs.openjdk.org/browse/JDK-8392965) | `XMLGregorianCalendar` のミリ秒が未指定と 0 の場合、同じ日時でも `equals` が真で `hashCode` が異なる。 | ハッシュ計算では未指定の秒の小数部を 0 として扱い、`getMillisecond()` の未指定値を保持する。`HashSet` で等しい日時を検索できる。 |
| [JDK-8369807](https://bugs.openjdk.org/browse/JDK-8369807) | `InflaterOutputStream` が同期フラッシュ後に途切れた zlib データを正常終了として扱い、展開済みのデータだけを返す。 | 入力を受け付けた後、終端に達せずに `finish()` または `close()` した場合は `EOFException` を送出する。途中の `flush()` と空のストリームの終了は引き続き可能。 |
| [JDK-8218945](https://bugs.openjdk.org/browse/JDK-8218945) | 大文字小文字を区別しない `ConcurrentSkipListSet` の `removeAll` に小文字のリストを渡すと、大文字の要素も削除される。 | 集合を走査し、引数の `contains` で削除対象を判定する。 |
| [JDK-8394083](https://bugs.openjdk.org/browse/JDK-8394083) | 変更不可マップの直列化データでキーと値の総数が奇数の場合、復元時に `InternalError` が発生する。 | `CollSer` で要素数を検証し、マップを構築する前に `InvalidObjectException` を送出する。 |
| [JDK-8207956](https://bugs.openjdk.org/browse/JDK-8207956) | `Collectors.groupingBy` が `checkedMap` に集計用リストを直接格納し、結果の値型が `String` のときに `ClassCastException` になる。 | `HashMap`、`LinkedHashMap`、`TreeMap`、`IdentityHashMap` を直接包む型検査付きマップでは、空の基底マップの複製で集計し、変換済みの結果だけを指定マップに格納する。独自のマップ実装は従来の処理を維持する。 |
| [JDK-8400211](https://bugs.openjdk.org/browse/JDK-8400211) | `AlphaComposite.Src` の合成で入力元を出力先に指定すると、入力元の赤い画素が合成先の青で上書きされる。 | 入力元と出力先が同一の場合、合成前に合成先の画素をコピーせず、元の画素を読み取ってから書き込む。 |
| [JDK-8400265](https://bugs.openjdk.org/browse/JDK-8400265) | 原点を (1, 1) に移したラスタを合成すると、OpenJDK では `IllegalArgumentException`、unjw では `ArrayIndexOutOfBoundsException` になる。 | 入力元・合成先・出力先それぞれの原点を基準に画素を読み書きし、合成前のコピーにも原点の差を反映する。 |
| [JDK-4759386](https://bugs.openjdk.org/browse/JDK-4759386) | `Color.HSBtoRGB(-2e-8f, 1, 1)` の結果が赤にならず、OpenJDK では黒、unjw ではマゼンタになる。 | 丸めで色相がちょうど 1 周になった場合は 0 と同じ色として扱う。`getHSBColor` にも適用する。 |
| [JDK-6530897](https://bugs.openjdk.org/browse/JDK-6530897) | `Arrays.copyOfRange(new int[10], Integer.MIN_VALUE, 10)` で範囲の長さがオーバーフローし、`IllegalArgumentException: -2147483648 > 10` になる。 | 先に開始位置と終了位置を直接比較し、開始位置が配列の範囲外なら長さの計算・メモリー確保の前に `ArrayIndexOutOfBoundsException` を送出する。終了位置だけが配列長を超える場合は従来どおり不足分を補う。 |
| [JDK-8398468](https://bugs.openjdk.org/browse/JDK-8398468) | `MultiPixelPackedSampleModel` で 1 画素が 32 ビットの場合、読み出し結果が常に 0 になり、書き込んでも値が変わらない。 | 全ビットが 1 の値を右シフトしてマスクを作り、32 ビットの場合は全ビットを保持する。 |
| [JDK-8352407](https://bugs.openjdk.org/browse/JDK-8352407) | 1×1 の RGB 画像で画素間隔を 4 バイトにすると、最後の未使用バイトがないため `Raster.createWritableRaster` が `RasterFormatException` を送出する。 | モデル自身が確保したバッファーでは最後の色成分までの領域で足りるため、末尾の余白を要求しない。 |
| [JDK-4847156](https://bugs.openjdk.org/browse/JDK-4847156) | BGR・ABGR のラスタを `setRect` で部分コピーすると、コピー元の左上から誤った画素を読み込む。 | コピー先と重なる範囲の座標を、画素の成分順にかかわらずコピー元にも適用する。 |
| [JDK-4698403](https://bugs.openjdk.org/browse/JDK-4698403) | `BufferedImage.copyData` に画像からはみ出すラスタを渡すと `ArrayIndexOutOfBoundsException` になる。 | 画像とコピー先が重なる部分だけを更新する。重ならない場合も指定されたラスタをそのまま返す。 |
| [JDK-6594302](https://bugs.openjdk.org/browse/JDK-6594302) | `DirectColorModel.getDataElements(int[], int, Object)` に出力先として型の違う配列を渡しても、別の配列を確保して成功する。 | [Java 25 の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/java/awt/image/DirectColorModel.html#getDataElements(int%5B%5D,int,java.lang.Object)) に従い、不一致なら `ClassCastException` を送出する。出力先が null のときだけ配列を確保する。 |
| [JDK-8393153](https://bugs.openjdk.org/browse/JDK-8393153) | `ConvolveOp` の端処理に 42 を指定すると、実際にはゼロで埋めるのに `getEdgeCondition()` が 42 を返す。 | 未定義の値は構築時に `EDGE_ZERO_FILL` として記録する。従来のフィルター結果を維持し、取得した端処理の値と一致させる。 |
| [JDK-8306701](https://bugs.openjdk.org/browse/JDK-8306701) | `new ColorConvertOp(null)` で ARGB 画像から白黒の画像に変換すると、出力先を指定していても `IllegalArgumentException` になる。 | プロファイル指定がなく出力先がインデックスカラーの場合、sRGB の中間画像を使ってパレットに変換する。出力先と入力元の寸法の一致も検査する。 |
| [JDK-6350928](https://bugs.openjdk.org/browse/JDK-6350928) | `new URL(base, "?val=2")` が元の URL の末尾のファイル名を取り除く。 | [RFC 3986 の解決例](https://www.rfc-editor.org/rfc/rfc3986.html#section-5.4.1) に合わせ、クエリのみの参照では元のパスをそのまま使う。HTTP・file・JAR で確認。 |
| [JDK-6579275](https://bugs.openjdk.org/browse/JDK-6579275) | `jar:file:a.jar!/a/..` に対し空文字を相対 URL に指定すると `jar:file:a.jar!/a/` になる。 | 空参照ではエントリー名とクエリを保持し、ドット部分を正規化しない。`URI.resolve("")` の部分は JDK-6920138 で対応済み。 |
| [JDK-8280911](https://bugs.openjdk.org/browse/JDK-8280911) | JAR 内の `😀.txt` の URL が `%ed%a0%bd%ed%b8%80.txt` になり、`Class.getResourceAsStream` が `IllegalArgumentException` を送出する。 | エントリー名を UTF-8 のバイト単位でエスケープし、`%f0%9f%98%80.txt` とする。URL とクラスの両方から内容を読み出せる。 |
| [JDK-8271919](https://bugs.openjdk.org/browse/JDK-8271919) | `Pattern.CANON_EQ` でパターンが Ω（U+03A9）、入力が Ω（U+2126）だと一致せず、逆方向では一致する。K と K の組み合わせでも同様。 | [正規等価の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/regex/Pattern.html#CANON_EQ) に合わせ、単一文字や ASCII だけのリテラルでも正規分解した結果を比較する。キャプチャーの位置と文字列は元の入力に従う。 |
| [JDK-6824780](https://bugs.openjdk.org/browse/JDK-6824780) | `x-windows-iso2022jp` で「√∫⊥￢」を符号化すると拡張領域の `2D75 2D72 2D76 7C7B` を使う。 | この4文字の出力は標準領域の `2265 2269 225D 224C` を優先する。復号時には従来の拡張領域も受け付ける。 |
| [JDK-8241711](https://bugs.openjdk.org/browse/JDK-8241711) | 恒等変換で `OutputKeys.ENCODING` に `ISO-8859-1` を指定しても、`StreamSource` から `StAXResult` に出力した XML 宣言に反映されない。 | `XMLStreamWriter` と `XMLEventWriter` の両方へ明示された文字コードを渡す。スタイルシート指定は今回の確認範囲外。 |
| [JDK-8145963](https://bugs.openjdk.org/browse/JDK-8145963) | 内部 DTD の `#FIXED` 属性が `XMLEventReader` で空要素 `<x/>` から欠落する。unjw では内容のある要素でも欠落した。 | 要素の表記にかかわらず固定値・既定値を補い、明示された属性を優先する。補った属性は `isSpecified()` が偽になる。 |
| [JDK-8156925](https://bugs.openjdk.org/browse/JDK-8156925) | `DocumentBuilder.parse` が XML 1.0 第5版で有効な `<😀/>` を拒否する。 | DOM 読み込みで補助文字を含む要素名・属性名・接頭辞を保持する。U+F0000 以上や不一致の終了タグは拒否する。 |
| [JDK-6785375](https://bugs.openjdk.org/browse/JDK-6785375) | 存在しない外部 DTD を指定すると OpenJDK 25 は元の宣言の代わりにエラーコメントを返し、unjw は DTD イベントを返さなかった。 | 外部ファイルを取得せず、入力の `<!DOCTYPE …>` を前後のコメントや処理命令と同じ文書順で返す。内部サブセットも保持する。 |
| [JDK-8003417](https://bugs.openjdk.org/browse/JDK-8003417) | 非 null キーが1件の `WeakHashMap` で末尾を超えて `next()` を呼び、例外後に `remove()` してもキーが残る。 | `hasNext()` が偽を返した後や `next()` が失敗した後も、最後に返した要素を1回だけ削除できる。 |
| [JDK-8190402](https://bugs.openjdk.org/browse/JDK-8190402) | `de-DE-u-nu-deva` の `DecimalFormatSymbols` が小数点に `.`、桁区切りに `,` を使う。 | [CLDR の記号定義](https://github.com/unicode-org/cldr/blob/release-47/common/main/root.xml)で `latn` を参照する数字体系では、数字を指定の体系にし、記号にはそのロケールのラテン数字用設定を使う。例は `१.२३४,५०`。 |
| [JDK-4242722](https://bugs.openjdk.org/browse/JDK-4242722) | `ColorModel` の派生クラスから転送型に `-1`、`6` や `DataBuffer.TYPE_UNDEFINED` を渡してもその値で初期化できた。 | 転送型を指定する保護コンストラクターで `TYPE_BYTE` から `TYPE_DOUBLE` までの6種類を受け付け、範囲外なら `IllegalArgumentException` を送出する。 |
| [JDK-5052416](https://bugs.openjdk.org/browse/JDK-5052416) | `String.format("%10.-4f", 10.5)` が幅の先頭の `1` を変換文字とみなして `UnknownFormatConversionException` を送出する。 | 精度が −2 以下の場合、`IllegalFormatPrecisionException.getPrecision()` で指定値を返す。`int` の範囲外では `Integer.MIN_VALUE`。符号付きの `-0` と `-1` は従来どおり書式の構文エラーとする。 |
| [JDK-8222547](https://bugs.openjdk.org/browse/JDK-8222547) | `Manifest.write` が属性値中の連続改行を空行のまま出力し、再読み込みで別セクションと解釈されて `IOException` になる。 | CR・LF・CRLF をそれぞれ継続行の区切りに変換する。空の継続行にも先頭の空白を付ける。[JAR 仕様](https://docs.oracle.com/en/java/javase/25/docs/specs/jar/jar.html#name-value-pairs-and-sections)に従い、再読み込み時には改行を除いて連結する。 |
| [JDK-8263924](https://bugs.openjdk.org/browse/JDK-8263924) | 改行とタブを含む長い `Bundle-Copyright` を固定バイト数で折り返すと、継続行の先頭に空白がなく、書き出したマニフェストを再読み込みできない。 | 改行ごとに行の幅を数え直し、継続行の先頭の空白を含めて72バイト（Java 8 設定では70バイト）以内に折り返す。元のタブと空白は保持する。 |
| [JDK-8015110](https://bugs.openjdk.org/browse/JDK-8015110) | `BreakIterator.following(末尾)` と `preceding(先頭)` が現在位置を移動する。Java 25 の文字境界では先頭から末尾を指定すると末尾そのものを返す。 | [各メソッドの仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/text/BreakIterator.html#following(int))に合わせて `DONE` を返し、現在位置を維持する。文字・単語・行・文の境界で確認。 |
| [JDK-6609664](https://bugs.openjdk.org/browse/JDK-6609664) | `BreakIterator.getLineInstance(Locale.US)` が `1940’s` の `’` の直後を改行位置と判定する。 | 英数字に挟まれた U+2019 は行境界の判定で ASCII のアポストロフィと同様に扱う。空白の前の閉じ引用符は従来の規則を使う。 |
| [JDK-8032926](https://bugs.openjdk.org/browse/JDK-8032926) | `Pattern.CANON_EQ` で `\Qé\E` が合成済みの `é` にも `e` と結合アクセントの列にも一致しない。 | 引用範囲では正規表現の選択肢に展開せず、文字列の正準等価性を照合する。キャプチャ位置と内容は元の入力に基づく。 |
| [JDK-8242628](https://bugs.openjdk.org/browse/JDK-8242628) | `HttpCookie.parse` で `Expires=Sun, 01-Jul-2040 19:19:08 UTC` を指定すると、未来の日付でも OpenJDK 25 は `Max-Age=0`、unjw は `-1` と判定した。 | [RFC 6265 §5.1.1](https://www.rfc-editor.org/rfc/rfc6265.html#section-5.1.1) に沿って日時を UTC として解釈する。末尾の `GMT` は必須とせず、`Max-Age` の優先と旧形式の `GMT-0500` などのオフセット処理は維持する。 |
| [JDK-8232512](https://bugs.openjdk.org/browse/JDK-8232512) | 空または 3 バイトの `MemoryCacheImageInputStream` で `skipBytes(5000)` と `skipBytes(5000L)` がともに 5000 を返し、位置が 10000 になる。 | [仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/javax/imageio/stream/ImageInputStream.html#skipBytes(int))に従い、実際に読み飛ばしたバイト数を返す。空なら 0 と 0、3 バイトなら 3 と 0 になり、末尾で止まる。 |
| [JDK-6988771](https://bugs.openjdk.org/browse/JDK-6988771) | `StringReader` から `abcdefghij` と空白の繰り返しを `Scanner.next()` で読むと、94 番目の単語で `match().start()` が 1023 から 0 にずれる。文字列を直接渡した場合は unjw で再現しない。 | 入力バッファから除いた UTF-16 コード単位数を一致結果に保存し、`start()` と `end()` は入力先頭からの位置（1023 と 1033）を返す。部分一致の位置も補正し、不一致のグループは −1 を保つ。 |
| [JDK-8203662](https://bugs.openjdk.org/browse/JDK-8203662) | `ArrayList` と `Vector` で `replaceAll` による値の置換だけで既存のイテレータや部分リストが `ConcurrentModificationException` を送出する。 | 値の置換では構造変更のカウンタを進めない。イテレータと部分リストから置換後の値を読み取れる。置換関数が要素を追加した場合は引き続き例外を送出する。 |
| [JDK-8399848](https://bugs.openjdk.org/browse/JDK-8399848) | `Collections.synchronizedSortedSet` で包んだ集合の `reversed().headSet(2).clear()` が `UnsupportedOperationException` になる。 | 部分集合のイテレータが最後に返した要素を削除する。`hasNext()` で先読みした要素と区別し、`clear`、`removeIf`、`retainAll` でも元の集合の範囲外を保持する。 |
| [JDK-8303112](https://bugs.openjdk.org/browse/JDK-8303112) | インスタンスメソッド内のローカルクラスで、明示した引数 1 個にアノテーションを付けたとき、コンストラクタの引数は 2 個なのに `getParameterAnnotations()` は 1 行しか返さない。 | 外側のインスタンスの先頭行を空にし、明示した引数にアノテーションを対応付ける。キャプチャした変数があれば末尾に空の行を補う。 |
| [JDK-8359041](https://bugs.openjdk.org/browse/JDK-8359041) | 列挙型のコンストラクタで明示した 2 番目の引数の型アノテーションが、`getAnnotatedParameterTypes()` では列挙定数の序数の引数に現れる。 | コンパイラが追加した名前と序数の 2 引数を考慮し、実際の 4 番目の引数に型アノテーションを対応付ける。 |
| [JDK-8087197](https://bugs.openjdk.org/browse/JDK-8087197) | 報告の連続エスケープの入力を変えて再現。`CompositeName` の 1 要素が `part/` と末尾のバックスラッシュ 1～5 個からなると、`toString()` で閉じ引用符までエスケープされ、再解析で `InvalidNameException` が発生する。 | 末尾がエスケープ文字のときは引用符で囲まず区切り文字と末尾をエスケープする。後続の要素がある場合も元の名前に戻せる。 |
| [JDK-8399847](https://bugs.openjdk.org/browse/JDK-8399847) | `Collections.synchronizedSortedSet` の逆順ビューに既存の要素を追加すると、集合が変わらなくても `true` を返す。 | 元の集合の `add` の戻り値を返し、重複時は `false` になる。 |
| [JDK-8400637](https://bugs.openjdk.org/browse/JDK-8400637) | `Vector` の `getFirst`・`getLast`・`removeFirst`・`removeLast` が、モニターを保持せずにサイズ確認と添字操作を呼ぶ。 | 操作の開始から終了まで同じ `Vector` をロックし、空の場合も例外送出時に解放する。 |
| [JDK-8400819](https://bugs.openjdk.org/browse/JDK-8400819) | `Collections.synchronizedSortedMap` の `pollFirstEntry` がロックの外で反復子を取得する。 | `firstEntry`・`lastEntry`・`pollFirstEntry`・`pollLastEntry` の全体を共通のロックで保護し、元のマップに委譲する。 |
| [JDK-8176407](https://bugs.openjdk.org/browse/JDK-8176407) | `Scanner` の区切り文字がカンマまたは `#,#` で、1024 文字の読み込みが `#,` で終わると、途中のカンマで分割され、前後のトークンに `#` が残る。unjw では `StringReader` で再現し、文字列を直接渡すと再現しない。 | より前から始まる区切り候補が入力端に達した場合は続きを読んで再判定し、報告例の末尾 2 トークンの長さを 189・13 から 188・12 に修正。 |
| [JDK-8162501](https://bugs.openjdk.org/browse/JDK-8162501) | インスタンスメソッド内のローカルクラスで、コンストラクタに外側インスタンスの受信側を明記しても `getAnnotatedReceiverType()` が `null`。 | 暗黙の外側引数がある名前付きローカルクラスでは外側の型と受信側の型注釈を返す。静的メソッド内で同型の引数を明示しただけの場合は `null` のまま。 |
| [JDK-8039163](https://bugs.openjdk.org/browse/JDK-8039163) | 同じ宣言元と名前を持つ独自実装の `TypeVariable` との比較で、左右を入れ替えると `equals` の真偽が変わる。 | 実装クラスによらず、宣言元と名前の両方が一致するかを判定する。 |
| [JDK-8398013](https://bugs.openjdk.org/browse/JDK-8398013) | `ConstantInstruction.ofLoad` が定数プールの添字が 255 を超えるエントリーでも `LDC` を受け付ける。 | 添字が 1 バイトに収まらない場合は作成時に `IllegalArgumentException` を送出する。`LDC_W` は 256 も扱える。 |
| [JDK-8194628](https://bugs.openjdk.org/browse/JDK-8194628) | `RFC_1123_DATE_TIME` に `ResolverStyle.STRICT` を指定しても 9 桁の年や 1 桁の時を受け付ける。 | 厳密解析では日を 1～2 桁、年を 4 桁、時・分・秒を各 2 桁に制限する。既定の `SMART` の受理範囲は維持する。 |
| [JDK-6536966](https://bugs.openjdk.org/browse/JDK-6536966) | `SerialRef.getObject(map)` が参照先を型マップのキーとして検索し、元の `Ref` が返せる値を取得できない。 | 参照先がある場合は `Ref.getObject(map)` に渡して型マッピングを適用する。 |
| [JDK-8250677](https://bugs.openjdk.org/browse/JDK-8250677) | `ModuleDescriptor.Version` はビルド番号の `1+1` とプレリリースの `1-1` を同順位と判定した。 | 最初の `+` からビルド番号として解析する。プレリリースを先に並べ、同値な版ではハッシュ値を一致させる。 |
| [JDK-8221374](https://bugs.openjdk.org/browse/JDK-8221374) | `ModuleDescriptor.Builder.uses("p.var")` が型名として `var` を受理した。 | 対象の Java 版で型名に使えない `var`、`yield`、`record`、`sealed`、`permits` を末尾に持つクラス名を拒否する。パッケージ部分では許可する。 |
| [JDK-8391649](https://bugs.openjdk.org/browse/JDK-8391649) | `new Rdn("").getType()` が `IndexOutOfBoundsException` を送出し、`new LdapName("cn=b,").size()` が 2 を返した。 | 空の RDN はコンストラクターと `LdapName.add` で `InvalidNameException` とする。空の DN や空の属性値は許可する。 |
| [JDK-7065230](https://bugs.openjdk.org/browse/JDK-7065230) | 既定ロケールがトルコ語の場合、`LogStream.parseLevel` は `silent` と `brief` の両方を −1 と判定した。 | `Locale.ROOT` で大小文字を変換し、`silent` は 0、`brief` は 10 を返す。 |
| [JDK-6576056](https://bugs.openjdk.org/browse/JDK-6576056) | 2³¹−1 個と 2³¹ 個の要素を持つ遅延生成の集合で、`equals` は片方向だけ `true` になった。 | 両方の `size()` が `Integer.MAX_VALUE` なら双方向の包含を検査する。マップのエントリ集合にも適用する。 |
| [JDK-8311905](https://bugs.openjdk.org/browse/JDK-8311905) | 末尾だけが 1 の 2²⁵+1 ワードの配列を `BitSet.valueOf` に渡すと、`length()` が −2147483647 になった。 | 4 種類の入力で末尾のゼロを除き、2²⁵ ワードを超えれば `IllegalArgumentException` を送出する。 |
| [JDK-8246714](https://bugs.openjdk.org/browse/JDK-8246714)、[JDK-8205976](https://bugs.openjdk.org/browse/JDK-8205976) | 同じ JAR を 2 つのローダーで開き両方で 1 バイト読んだ後、一方を閉じると他方の次の読取りが `ZipException` になった。 | ローダーのストリームごとに専用の JAR を開き、別のローダーの読取りを継続できるようにした。 |
| [JDK-8295392](https://bugs.openjdk.org/browse/JDK-8295392)、[JDK-4523159](https://bugs.openjdk.org/browse/JDK-4523159) | `probe.jar` の資源を `dir!/probe.jar` から読むと `getResourceAsStream` が `null` になった。 | マウント先から JAR URL を生成する際にパス中の `!/` を `%21/` とし、通常の項目とリソースバンドルを読み出せるようにした。 |
| [JDK-8193496](https://bugs.openjdk.org/browse/JDK-8193496) | `no_NO_NY` の同じ資源を 2 回検索すると、初回は `nn_NO`、次回は `no_NO_NY` の異なる値を返した。 | 旧形式のロケールでは完全一致のキャッシュを先取りせず、再検索でも `nn_NO` を優先する。 |
| [JDK-6459435](https://bugs.openjdk.org/browse/JDK-6459435) | 小さな 2 項目分の圧縮データを渡した後、2 項目目の読取りで追加の入力を要求した。 | 展開時に押し戻したデータがあればその範囲だけを補充し、次の送信を待たず両項目を読み切る。 |
| [JDK-6235096](https://bugs.openjdk.org/browse/JDK-6235096) | 書込み可能な空のシステム設定ディレクトリを指定したが、設定は `java.home/.systemPrefs` に保存された。 | 明示された `java.util.prefs.systemRoot` 配下に初回から保存する。既定の保存先の選択は維持した。 |
| [JDK-5049959](https://bugs.openjdk.org/browse/JDK-5049959) | 設定値に U+0003 を含めると、別プロセスで同時に保存した正常値も読めなかった。 | 制御文字を含む内部マップを XML 1.1 で保存し、旧形式の数値参照も復元する。別プロセスで通常値、制御文字、文字参照に似た文字列を再読込みした。 |
| [JDK-8239054](https://bugs.openjdk.org/browse/JDK-8239054)、[JDK-6807451](https://bugs.openjdk.org/browse/JDK-6807451) | 別々の 10 ファイルを JAR URL で読み、ストリームを閉じて GC を要求した後も、キャッシュ有効時は 10 個、無効時は 0 個が開いていた。 | URL キャッシュを弱参照に変更。利用中の共有は維持し、参照を手放して GC 後の Linux の残存ファイル数は 0 個。Windows の削除可否は未検証。 |
| [JDK-8225158](https://bugs.openjdk.org/browse/JDK-8225158)、[JDK-8315993](https://bugs.openjdk.org/browse/JDK-8315993) | `findResources` と `getResources` の URL から読み、ストリームとローダーを閉じても、再接続で同じ開いた `JarFile` を取得できた。 | 検索専用の JAR は検索後に閉じる。取得 URL の利用者が保持する JAR は共有し、利用者がなくなり GC 後に Linux で両経路とも 10 個中 0 個が残った。 |
| [JDK-8328894](https://bugs.openjdk.org/browse/JDK-8328894) | ローカルプロキシで 407 と本文 err を返した。文字列ハンドラーの結果は HTTP で err、HTTPS の CONNECT で null だった。 | CONNECT が拒否された場合もプロキシ応答の本文をハンドラーに渡す。HTTP と HTTPS 両方で 407 と err を確認した。 |
| [JDK-8201131](https://bugs.openjdk.org/browse/JDK-8201131)、[JDK-6208166](https://bugs.openjdk.org/browse/JDK-6208166) | 自分自身を含む集合と、基底クラスの親参照を経由して子の集合に戻る構造のどちらも、復元時に NullPointerException が発生した。 | 復元中のオブジェクトを集合に加える際はフィールド設定後にハッシュ値を計算する。自己参照と親子参照を確認した。 |
| [JDK-8398752](https://bugs.openjdk.org/browse/JDK-8398752) | 正常な JAR と ZIP64 の両方で、ファイルシステムを閉じても読取チャネルの isOpen() が true だった。 | 読取チャネルも ZIP ファイルの閉鎖を検査する。ZIP64 で閉鎖後に isOpen() が false、size() が ClosedChannelException になることを確認した。 |
| [JDK-8398447](https://bugs.openjdk.org/browse/JDK-8398447) | インタフェースから取得した toString を explicitCastArguments で変換すると、実装していない文字列でも呼出しに成功した。 | インタフェースに由来するメソッドの呼出しで実際のレシーバーを検査し、不適合なら ClassCastException にする。実装するレシーバーも確認した。 |
| [JDK-8394638](https://bugs.openjdk.org/browse/JDK-8394638) | 同じ破損データで FileSystems.newFileSystem(URI, Map) は拡張子が .zip なら ZipException、.custom なら原因のない ProviderNotFoundException を送出した。 | URI のスキームに一致したプロバイダーの例外を伝播する。独自プロバイダーの UnsupportedOperationException も確認した。パスによる探索は維持した。 |
| [JDK-8387305](https://bugs.openjdk.org/browse/JDK-8387305) | 版 45.3 のクラスにある ACC_STRICT 付きメソッドで accessFlags() が IllegalArgumentException を送出した。 | Java 25 のメンバーの accessFlags は宣言元クラス版で有効なビットに限定する。公開の maskToAccessFlags での無効ビット検査は維持した。 |
| [JDK-8385960](https://bugs.openjdk.org/browse/JDK-8385960) | ZIP64 の中央ディレクトリ長だけを 0 にしても開けた。その後のエントリ取得は OpenJDK で失敗し、unjw では成功した。 | 最後の物理レコードの直後にある ZIP64 END の宣言長を中央ディレクトリの実長と照合する。長さ 0 の破損例は開く時点で拒否し、正常な対照は読み取れた。 |
| [JDK-8384280](https://bugs.openjdk.org/browse/JDK-8384280) | Asia/Tokyo で 1948 年 12 月 21 日 10 時の Japan Daylight Time と Japan Standard Time はどちらも 01:00 UTC になった。 | 明示された夏時間名で現在の節約時間が 0 のときは直近の過去の夏時間差を使う。東京の夏時間名と標準時名を区別した。 |
| [JDK-8381377](https://bugs.openjdk.org/browse/JDK-8381377) | 外側のメソッドが欠落すると getEnclosingMethod() が InternalError、レコードのアクセサが欠落すると getAccessor() が null になった。 | 欠落した外側メソッドやレコードの必須アクセサに NoSuchMethodError を送出する。正常なアクセサも確認した。 |
| [JDK-8377049](https://bugs.openjdk.org/browse/JDK-8377049)、[JDK-7183387](https://bugs.openjdk.org/browse/JDK-7183387) | ZIP プロバイダーを直接呼ぶと、破損した .zip は ZipException、同じ内容の .custom は原因なしの UnsupportedOperationException になった。 | jar: 指定時は拡張子によらず ZipException を維持する。プロバイダー直接呼出しと FileSystems 経由の両方を検証した。 |
| [JDK-8352583](https://bugs.openjdk.org/browse/JDK-8352583) | defineClass 成功後、配列付きと直接バッファーは全バイトが残り、読み取り専用ヒープバッファーだけ残量 0 になった。 | 全種類のバッファーで残りを読み取ってからクラスを定義する。開始位置を 2 にした場合も位置が上限に達した。 |
| [JDK-8272483](https://bugs.openjdk.org/browse/JDK-8272483) | 転送元が 1 バイト返した後に ClosedByInterruptException を送出すると、FileChannel.transferFrom は 1 を返した。 | 部分転送後も割り込み例外を伝える。通常の入出力例外では転送量を返す。転送元から例外を投げる方法で検証した。 |
| [JDK-8216990](https://bugs.openjdk.org/browse/JDK-8216990)、[JDK-5101298](https://bugs.openjdk.org/browse/JDK-5101298) | 子に destroy() を呼んで終了を待つと、標準出力と標準エラーがともに読めなかった。子の終了値は OpenJDK で 141、unjw で 42 だった。 | 終了要求で出力パイプを閉じず、終了処理が書いたデータを保持する。Linux で TERM 処理後に再度終了を要求し、両ストリームを EOF まで確認した。 |
| [JDK-8185485](https://bugs.openjdk.org/browse/JDK-8185485) | ウイグル語の SimpleDateFormat("a") で午前の長い表記を取得した。既定の短い時刻書式は HH:mm だった。 | Java 25 のウイグル語の a で午前・午後の略称を使い、解析では従来の長い表記も受理する。短い時刻の既定パターンは維持した。 |
| [JDK-8172817](https://bugs.openjdk.org/browse/JDK-8172817)、[JDK-8172815](https://bugs.openjdk.org/browse/JDK-8172815) | 公開クラスが非公開の親から継承した静的メソッドで、直接呼出しは成功し、revealDirect と LambdaMetafactory が失敗した。 | 継承した静的メソッドの参照クラスを保持し revealDirect のアクセス検査に使う。宣言元の報告は維持し Runnable による実行も確認した。 |
| [JDK-8150808](https://bugs.openjdk.org/browse/JDK-8150808) | ConcurrentSkipListSet の派生クラスでイテレーター取得直前に集合を空にすると、TreeSet の構築が NoSuchElementException で失敗した。 | ConcurrentSkipListSet は走査で得た要素を順に挿入する。イテレーター取得時に縮小・拡大の両方を模擬した。 |
| [JDK-8147071](https://bugs.openjdk.org/browse/JDK-8147071) | Linux の新しいネットワーク名前空間で、アドレス未設定の lo を getByName で取得できなかった。 | Linux ではリンク層の情報も参照し、IP 未設定の機器をアドレス 0 件で列挙する。独立したネットワーク名前空間で一覧、名前、インデックスを確認した。 |
| [JDK-8144968](https://bugs.openjdk.org/browse/JDK-8144968) | sun.rmi.server.suppressStackTraces=true のとき、原因例外から消えたサーバーのフレームが抑制例外には残った。 | 原因と抑制例外の両方を同一性で追跡してサーバーのスタックを消す。循環する抑制例外で設定の有効・無効を確認した。 |
| [JDK-8052118](https://bugs.openjdk.org/browse/JDK-8052118) | 401 に対する getErrorStream() が通常の POST で本文を返し、固定長ストリーミングでは HttpRetryException の後に null を返した。 | 固定長ストリーミング時も送信の再試行をせず、401 の本文をエラーストリームから読めるようにした。 |
| [JDK-8013815](https://bugs.openjdk.org/browse/JDK-8013815)、[JDK-5039442](https://bugs.openjdk.org/browse/JDK-5039442) | 自動フラッシュを有効にした PrintStream で print('A') が 1 回フラッシュし、続く write(65) では回数が増えなかった。 | print(char) の符号化結果を 1 バイトずつ write(int) に渡す。通常文字と多バイト文字ではフラッシュせず、改行と明示的な配列書込みでは各 1 回フラッシュする。 |
| [JDK-7178900](https://bugs.openjdk.org/browse/JDK-7178900)、[JDK-4957674](https://bugs.openjdk.org/browse/JDK-4957674) | キー自身が所有する HashMap を復元すると、件数は 1 でもそのキーの get が null になった。 | 復元中のキーへの逆参照はそのフィールドの設定後に挿入する。後続項目の順序と null キーを含む LinkedHashMap の検索も確認した。 |
| [JDK-6877836](https://bugs.openjdk.org/browse/JDK-6877836) | 空行の先頭で Scanner.findInLine("^\\s*$") が null を返した。 | findInLine では行内の検索範囲をアンカーに使い、空行も検索する。改行を消費せず入力末尾は null に保つ。skip の正規表現の意味は変更していない。 |
| [JDK-6786955](https://bugs.openjdk.org/browse/JDK-6786955) | x-PCK で EEF9 FA54 FA5B が「げげの」に変換された。 | PCK の別名を JIS X 0208 の 2 区 44 点と 72 点に対応させ、¬¬∵ に復号する。正規の符号化と Windows-31J の復号は維持した。 |
| [JDK-6609703](https://bugs.openjdk.org/browse/JDK-6609703) | hu-HU で 16 時 55 分 59 秒の LocalTime を %tr で表示すると 04:55:59 DU. となり、午後の記号が時刻の後に付いた。 | ハンガリー語の %tr で午前・午後記号を時刻の前に置く。通貨記号は既に金額の後ろにあるため維持した。 |
| [JDK-6448699](https://bugs.openjdk.org/browse/JDK-6448699) | コンテキストローダーで読めるハンドラーを app.handlers に設定しても、ロガーのハンドラーは 0 個だった。 | システムローダーでハンドラーのクラスが見つからなかった場合のみコンテキストローダーでも検索する。設定に存在しないクラスが混じっても残りを登録する。 |
| [JDK-6200646](https://bugs.openjdk.org/browse/JDK-6200646) | 呼出元が渡した接続に対し、CachedRowSet.execute が UPDATE の準備前に setTransactionIsolation(2) を呼び、文を閉じた後に commit() した。 | 分離レベル設定と自動的なコミットを自身で開いた接続に限定した。自動コミット無効の模擬接続で UPDATE の実行と文だけの解放を確認した。 |
| [JDK-4964454](https://bugs.openjdk.org/browse/JDK-4964454) | 出力先が割り込み状態を解除して InterruptedIOException を投げると、StreamHandler.flush() 後に割り込みが消えていた。 | エラー通知に加えて割り込み状態を復元する。SocketTimeoutException では割り込み状態を変更しない。 |
| [JDK-8366663](https://bugs.openjdk.org/browse/JDK-8366663) | `MemoryUsage.from` で `init`、`used`、`committed`、`max` のいずれかが null のときに NullPointerException が発生した。 | [仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.management/java/lang/management/MemoryUsage.html#from(javax.management.openmbean.CompositeData))に従い、必須属性の欠落を IllegalArgumentException で通知する。引数自体が null の場合は null を返す。 |
| [JDK-8259980](https://bugs.openjdk.org/browse/JDK-8259980) | XML カタログに公開識別子だけで問い合わせると、`resolveResource` が NullPointerException を送出した。 | [LSResourceResolver](https://docs.oracle.com/en/java/javase/25/docs/api/java.xml/org/w3c/dom/ls/LSResourceResolver.html) でシステム識別子を省略した場合は公開識別子を検索する。未一致なら strict で CatalogException、continue と ignore で null を返す。 |
| [JDK-8134998](https://bugs.openjdk.org/browse/JDK-8134998) | XSLT スタイルシートの `exclude-result-prefixes` に未宣言の接頭辞を指定してもコンパイルが成功した。 | 各スタイルシートの宣言を調べ、未宣言の接頭辞を TransformerConfigurationException で拒否する。 |
| [JDK-8043276](https://bugs.openjdk.org/browse/JDK-8043276) | ルーマニア語で `ă` が `â` より後に並んだ。 | [CLDR 47 のルーマニア語順](https://github.com/unicode-org/cldr/blob/release-47/common/collation/ro.xml) に合わせて `ă` を `â` の前に配置し、コンマ付きの ș、ț もセディーユ付きの ş、ţ と同じ重みで比較する。 |
| [JDK-8250815](https://bugs.openjdk.org/browse/JDK-8250815) | 英語で `Antarctica/Troll` の夏時間の略称が標準時と同じ GMT になった。 | 英語の短い夏時間名を CEST とする。報告にある英領の他の 3 地域は既に BST を返した。 |
| [JDK-8394793](https://bugs.openjdk.org/browse/JDK-8394793) | 主スタイルシートで全要素の空白を削除しても、取り込んだ側で要素名 r に対する保持指定があると空白ノードが 2 個残った。 | [XSLT 1.0 §3.4](https://www.w3.org/TR/1999/REC-xslt-19991116#strip) に沿ってインポートの優先順位を先に比較し、同じ優先順位ならより具体的な名前指定を使う。 |
| [JDK-8230359](https://bugs.openjdk.org/browse/JDK-8230359) | 同一の XML 宣言を渡しても DOMSource と StreamSource で standalone の有無と値が変わった。 | 入力での省略、yes、no を区別し、出力プロパティーを優先する。出力の文字コードは入力の宣言から独立させた。 |
| [JDK-6870815](https://bugs.openjdk.org/browse/JDK-6870815) | DOM からの XML 出力に、指定していない standalone="no" が追加された。 | Document の既定の真偽値と明示された設定を区別し、未指定なら宣言に含めない。 |
| [JDK-8331888](https://bugs.openjdk.org/browse/JDK-8331888) | SAX の endEntity が実体の末尾の characters より先に届いた。 | 置換テキストの後に終了イベントを挿入する。入れ子の実体も確認した。 |
| [JDK-8305253](https://bugs.openjdk.org/browse/JDK-8305253) | DOCTYPE のない文書で EntityResolver2.getExternalSubset が呼ばれなかった。 | ルート名を読み取り、アプリケーションから返された外部サブセットを処理する。null の場合に暗黙のファイルアクセスは行わない。 |
| [JDK-6524460](https://bugs.openjdk.org/browse/JDK-6524460) | 外部識別子がないと EntityResolver2 が提供する実体が未宣言として拒否された。 | DOCTYPE 省略時にもリゾルバーの提供する宣言で実体を展開する。 |
| [JDK-6524042](https://bugs.openjdk.org/browse/JDK-6524042) | EntityResolver2.resolveEntity に外部 DTD と外部実体の名前が null として届いた。 | [EntityResolver2](https://docs.oracle.com/en/java/javase/26/docs/api/java.xml/org/xml/sax/ext/EntityResolver2.html) に沿って外部サブセットには [dtd]、パラメーター実体には % 付きの名前、一般実体には実体名を渡す。 |
| [JDK-6841139](https://bugs.openjdk.org/browse/JDK-6841139) | Object.wait の通知後、再取得を待つモニターを含む循環を ThreadMXBean が検出しなかった。 | 通知時に待機期限を解除して BLOCKED に遷移し、再取得まで所有者を追跡する。Condition の例は OpenJDK 25 で検出されたため対象外。 |
| [JDK-8385650](https://bugs.openjdk.org/browse/JDK-8385650) | SignedObject.getObject で内包オブジェクトを復元するときに、元の入力ストリームのフィルターが適用されなかった。 | 読み込み時のフィルターを直列化対象外のフィールドに保持し、内部の ObjectInputStream に設定する。 |
| [JDK-8345139](https://bugs.openjdk.org/browse/JDK-8345139) | Provider で別名を先に登録して中間参照すると別名が消えた。別名が別の別名を指す場合も、登録順によってサービスを取得できなかった。 | 報告 1.1・1.2 と 2.2 の登録順の問題に対応。検索時に現在の別名をたどり、循環時は登録数を上限に停止する。2.2 は直列化前後に相当する登録順を put で再現。Provider サブクラスの直列化は、今回の登録例では OpenJDK 25 は復元に成功し、unjw は writeObject でカスタム直列化未対応の UnsupportedOperationException。復元後の検索は未確認。 |
| [JDK-8400395](https://bugs.openjdk.org/browse/JDK-8400395) | 証明書のない PKCS12 秘密鍵エントリーを取得すると NullPointerException が漏れた。 | PrivateKeyEntry の構築時に証明書鎖が欠落または不正であれば、原因を保持した UnrecoverableEntryException に変換する。 |
| [JDK-8255739](https://bugs.openjdk.org/browse/JDK-8255739) | 非 ASCII の dNSName が置換文字を含む名前として返された。 | GeneralName の IA5String に非 ASCII があれば不正な名前として扱い、解析不能な任意拡張を返さない。 |
| [JDK-8401068](https://bugs.openjdk.org/browse/JDK-8401068) | 1・2・4 ビットのグレースケール PNG で、透過キーと一致する非ゼロの画素も不透明になった。 | グレー値を出力のビット深度に変換する前に tRNS と比較する。[PNG 回帰試験](../tests/fixtures/PngGrayKeyProbe.java)で 8 ビットも確認した。 |
| [JDK-8350544](https://bugs.openjdk.org/browse/JDK-8350544) | 4 ビット BMP に 4 色だけ書き出しても、パレットが 16 色あることを示す biClrUsed = 0 になった。 | 最大色数より少ない場合に実際のパレット数を記録する。[BMP 回帰試験](../tests/fixtures/BmpPaletteSizeProbe.java)で再読込みと画素の一致を確認した。 |

[リフレクションとメソッドハンドル](../tests/check-core-library-reflection.sh)、[IP 未設定のインタフェース](../tests/check-unconfigured-interface.sh)はそれぞれ専用のスクリプトで検証する。後者は Linux のネットワーク名前空間を使う。

[子プロセス](../tests/fixtures/CoreLibraryProcessProbe.java)、[ログのクラス読込み](../tests/fixtures/CoreLibraryHandlerProbe.java)、[RowSet](../tests/fixtures/CoreLibraryRowSetProbe.java)、[循環参照](../tests/fixtures/CoreLibraryCycleProbe.java)、[日時処理](../tests/fixtures/CoreLibraryDateProbe.java)は [基本ライブラリ試験](../tests/check-core-library-bugs.sh) に含む。[RMI の例外転送](../tests/compare-rmi-value.sh)と [HTTP の認証エラー](../tests/check-core-library-http.sh)はローカルソケットを使う。日時の書式は CLDR 47 の [ハンガリー語](https://github.com/unicode-org/cldr/blob/release-47/common/main/hu.xml) と [ウイグル語](https://github.com/unicode-org/cldr/blob/release-47/common/main/ug.xml) を照合した。

[ZIP ファイルシステム](../tests/fixtures/CoreLibraryZipFsProbe.java)と [PCK](../tests/fixtures/CoreLibraryPckProbe.java) の試験も以下のスクリプトに含む。PCK の別名は illumos の [NEC 拡張からの変換](https://github.com/illumos/illumos-gate/blob/master/usr/src/lib/iconv_modules/ja/common/japanese.h#L740-L742)、[JIS への対応](https://github.com/illumos/illumos-gate/blob/master/usr/src/lib/iconv_modules/ja/common/PCK_TO_Unicode.c#L138-L161)、[Unicode 対応表](https://github.com/illumos/illumos-gate/blob/master/usr/src/lib/iconv_modules/ja/common/jfp_jis_to_ucs2.h#L401-L407) を照合した。

[入出力とクラス定義](../tests/fixtures/CoreLibraryIoProbe.java)、[文字処理と集合](../tests/fixtures/CoreLibraryTextProbe.java)、[JAR・ZIP とロケール](../tests/fixtures/CoreLibraryArchiveProbe.java)、[設定の永続化](../tests/fixtures/CoreLibraryPreferencesProbe.java)、[モジュール](../tests/fixtures/ModuleVersionHashProbe.java)、[LDAP と RMI](../tests/fixtures/CoreLibraryNamesProbe.java)、[大きな集合とマップ](../tests/fixtures/CoreLibrarySetProbe.java)の回帰試験は [check-core-library-bugs.sh](../tests/check-core-library-bugs.sh) に含む。[BitSet の上限試験](../tests/fixtures/BitSetCapacityProbe.java)は入力ごとに約 256 MiB の配列を使うため、`tools/low-load env UNJW_TEST_LARGE_BITSET=1 bash tests/check-core-library-bugs.sh 25` で追加する。

[回帰試験](../tests/check-unresolved-openjdk.sh)は `tools/low-load bash tests/check-unresolved-openjdk.sh` で実行する。[受信側型と型変数](../tests/fixtures/OpenJdkReflectTypesProbe.java)、[定数プールの添字](../tests/fixtures/OpenJdkLdcIndexProbe.java)、[RFC 1123 の厳密解析](../tests/fixtures/OpenJdkStrictRfcProbe.java)、[SQL 参照の型マッピング](../tests/fixtures/OpenJdkSerialRefProbe.java)、[逆順集合と同期付きコレクション](../tests/fixtures/OpenJdkSequencedProbe.java)、[JNDI の名前の再解析](../tests/fixtures/OpenJdkNamingEscapeProbe.java)、[コンストラクタの引数と型のアノテーション](../tests/fixtures/OpenJdkConstructorAnnotationProbe.java)、[リストの一括置換](../tests/fixtures/OpenJdkReplaceAllProbe.java)、[降順の部分集合](../tests/fixtures/OpenJdkSortedRangeProbe.java)、[Scanner の一致位置](../tests/fixtures/OpenJdkScannerPositionProbe.java)、[画像ストリームの読み飛ばし](../tests/fixtures/OpenJdkImageSkipProbe.java)、[Cookie の有効期限](../tests/fixtures/OpenJdkCookieExpiryProbe.java)、[境界検索と正規表現の引用](../tests/fixtures/OpenJdkTextBoundaryProbe.java)、[JAR マニフェストの継続行](../tests/fixtures/OpenJdkManifestFoldProbe.java)、[色モデルの転送型](../tests/fixtures/OpenJdkTransferTypeProbe.java)、[負の精度](../tests/fixtures/OpenJdkFormatPrecisionProbe.java)、[弱参照マップの反復](../tests/fixtures/OpenJdkWeakIteratorProbe.java)、[数字体系と区切り記号](../tests/fixtures/OpenJdkNumberSymbolsProbe.java)、[XML の名前・DTD・固定属性・出力文字コード](../tests/fixtures/OpenJdkXmlProbe.java)、[相対 URL と JAR 内の補助文字](../tests/fixtures/OpenJdkUrlReferenceProbe.java)、[画像の色変換とフィルター](../tests/fixtures/OpenJdkImageOpProbe.java)、[画素の読み書きと部分コピー](../tests/fixtures/OpenJdkRasterProbe.java)、[配列のコピー範囲](../tests/fixtures/OpenJdkArrayRangeProbe.java)、[色相変換とラスタ合成](../tests/fixtures/OpenJdkColorComposeProbe.java)、[並行ソート集合](../tests/fixtures/OpenJdkSkipSetProbe.java)、[変更不可マップの復元](../tests/fixtures/OpenJdkMapWireProbe.java)、[型検査付きマップへの集計](../tests/fixtures/OpenJdkCheckedGroupingProbe.java)、[圧縮データの終端](../tests/fixtures/OpenJdkInflaterFinishProbe.java)、[XML 日時のハッシュ値](../tests/fixtures/OpenJdkCalendarHashProbe.java)、[PCM のバイト順](../tests/fixtures/OpenJdkPcmProbe.java)、[JavaBeans のメソッド選択](../tests/fixtures/OpenJdkBeanOverloadProbe.java)、[画像の色成分と画素間隔](../tests/fixtures/OpenJdkImageModelProbe.java)、[ビット範囲と WAV 判定](../tests/fixtures/OpenJdkRangeMimeProbe.java)、[Java 25 の VarHandle 座標操作](../tests/fixtures/OpenJdkCoordinateProbe.java)、[文字コード変換](../tests/fixtures/OpenJdkCodecProbe.java)、[ストリームとランダムアクセス](../tests/fixtures/OpenJdkStreamProbe.java)、[週と和暦](../tests/fixtures/OpenJdkWeekProbe.java)、[XML 出力と期間型](../tests/fixtures/OpenJdkXmlOutputProbe.java)、[集合・マップ・乱数ストリーム](../tests/fixtures/OpenJdkBulkProbe.java)、[ZIP と JAR](../tests/fixtures/OpenJdkArchiveProbe.java)、[正規表現](../tests/fixtures/OpenJdkRegexProbe.java)、[書式・照合・復号・検索](../tests/fixtures/OpenJdkFormatProbe.java)、[URL とファイル URI](../tests/fixtures/OpenJdkNetworkProbe.java)、[ZIP ファイルシステム](../tests/fixtures/OpenJdkZipFsProbe.java)、[Java 2D の幾何計算](../tests/fixtures/OpenJdkGeometryProbe.java)、[JDBC と RowSet](../tests/fixtures/OpenJdkSqlProbe.java)、[入出力・パス・日時](../tests/fixtures/OpenJdkIoProbe.java)、[一般のケース](../tests/fixtures/OpenJdkUnresolvedProbe.java)、[文字列・数値・部分リスト](../tests/fixtures/OpenJdkTextCollectionsProbe.java)、[Java 21 以降のビュー](../tests/fixtures/OpenJdkViewsProbe.java)、[URI とリストの試験](../tests/fixtures/OpenJdkLibraryProbe.java)、[StAX の再読込](../tests/fixtures/StaxAttributeEscapeProbe.java)、[Java 25 のメモリー操作](../tests/fixtures/ForeignOverflowProbe.java)で、期待する値や例外を直接検査する。[JDK-8396822](https://bugs.openjdk.org/browse/JDK-8396822) のフレーム境界をまたぐ `readNBytes`、[JDK-8304325](https://bugs.openjdk.org/browse/JDK-8304325) の不正な MIME 型、[JDK-8218962](https://bugs.openjdk.org/browse/JDK-8218962)、[JDK-8394795](https://bugs.openjdk.org/browse/JDK-8394795)、[JDK-8399586](https://bugs.openjdk.org/browse/JDK-8399586)、[JDK-8381696](https://bugs.openjdk.org/browse/JDK-8381696)、[JDK-8223933](https://bugs.openjdk.org/browse/JDK-8223933)、[JDK-8383625](https://bugs.openjdk.org/browse/JDK-8383625) の各試験は修正前の unjw でも成功したので修正件数に含めていない。

[JDK-6831518](https://bugs.openjdk.org/browse/JDK-6831518) は [OpenJDK 25 の Unix 側の例外変換](https://github.com/openjdk/jdk25u/blob/master/src/java.base/unix/native/libnio/ch/Net.c#L125-L160)、[JDK-6455463](https://bugs.openjdk.org/browse/JDK-6455463) は [Windows の排他バインド](https://github.com/openjdk/jdk25u/blob/master/src/java.base/windows/native/libnet/net_util_md.c#L302-L353) を調べ、現行の両環境に共通する不具合から除外した。Windows での実行確認は行っていない。

標準ライブラリの報告を調べ、仕様や再現条件から修正対象外としたもの（2026-12-28 確認）

- [JDK-8014274](https://bugs.openjdk.org/browse/JDK-8014274) の 500 ミリ秒差は、`Date` 型の変数に格納した `Timestamp` 同士でも両方の環境で `after` と `before` が正しい順序を返した。
- [JDK-8199000](https://bugs.openjdk.org/browse/JDK-8199000) の 1969 年の同じ秒の小数部分 `.0001` と `.0011` は両方で `toInstant().getEpochSecond()` が一致した。負のミリ秒を整数の 1000 で割ると 0 に向かって丸められるため、報告の比較式では秒がずれて見える。
- [JDK-6582588](https://bugs.openjdk.org/browse/JDK-6582588) の補助文字の数値文字参照は `JEditorPane` で `&#128512;` を読み込むと OpenJDK 25 と同梱 Swing の両方で U+1F600 が保持された。
- [JDK-8302521](https://bugs.openjdk.org/browse/JDK-8302521) は無名パッケージの内部クラス名が `Outer$Inner` の場合、OpenJDK 25 の `ParameterizedType.toString()` で `Outer$` が欠落した。unjw では内部クラスの名前全体が保持された。
- [JDK-6783209](https://bugs.openjdk.org/browse/JDK-6783209) の `%5%` と `%-5%` は OpenJDK 25、unjw ともに左右の空白を含めて幅 5 になった。[JDK-8373044](https://bugs.openjdk.org/browse/JDK-8373044) の `%#g` で両方が送出する `FormatFlagsConversionMismatchException` は [Formatter の浮動小数点変換の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Formatter.html)に明記されている。
- [JDK-8033723](https://bugs.openjdk.org/browse/JDK-8033723) は米国ロケールで `parseLenient()` と `MM/dd/yyyy` を使い、両方で `01/01/+12345` を元の日付に戻せた。
- [JDK-6548423](https://bugs.openjdk.org/browse/JDK-6548423) は未走査のテキストを含む要素を別文書へ `adoptNode` で移した後も両方で文字列 `abc` を取得できた。
- [JDK-8342499](https://bugs.openjdk.org/browse/JDK-8342499) は拡張 for 文で末尾から 2 番目の要素をリストから直接削除しても両方で例外にならなかった。[ArrayList の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/ArrayList.html)では構造変更の検出はベストエフォートで、反復中の直接削除に対する例外は保証されないため変更しない。
- [JDK-8332529](https://bugs.openjdk.org/browse/JDK-8332529) の `DeflaterInputStream` が返す先頭の `0x78` は [zlib ヘッダーの CMF](https://www.rfc-editor.org/rfc/rfc1950.html#section-2.2) を表す。圧縮方式 8、ウィンドウサイズ 32 KiB の有効な値で、DEFLATE ブロックの先頭はヘッダーの後にある。
- [JDK-6469652](https://bugs.openjdk.org/browse/JDK-6469652) は 2048 バイトの読み取り要求に対して 1024 バイトしか返らないという報告。[PipedInputStream.read の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/io/PipedInputStream.html#read(byte%5B%5D,int,int))では要求した長さより少ない読み取りが許される。
- [JDK-8059011](https://bugs.openjdk.org/browse/JDK-8059011) の `Scanner.next(Pattern)` が送出する `InputMismatchException` は [NoSuchElementException のサブクラス](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/InputMismatchException.html)で、報告も説明の明確化を求めている。
- [JDK-7171390](https://bugs.openjdk.org/browse/JDK-7171390) の正規表現 `[A-z]` は `Z` と `a` の間の記号を含む。`[A-Za-z]` と置換結果が異なるのは指定した範囲の違いによる。
- [JDK-8253627](https://bugs.openjdk.org/browse/JDK-8253627) は OpenJDK の MIME Base64 デコーダー内部の条件式についての指摘で、報告者も復号結果に相違はないとしている。
- [JDK-8300106](https://bugs.openjdk.org/browse/JDK-8300106) の通貨記号は報告の対象が JDK 19u 以前に限られる。
- [JDK-8329295](https://bugs.openjdk.org/browse/JDK-8329295) は `jdk.xml.dtd.support=ignore` で `<!DOCTYPE a><a/>` を DOM に読み込むと OpenJDK 25 では `NullPointerException` が発生し、unjw ではルート要素 `a` を取得できた。
- <a id="qname-empty-local"></a>[JDK-7052996](https://bugs.openjdk.org/browse/JDK-7052996) の空のローカル名は [QName の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.xml/javax/xml/namespace/QName.html)が許容している。`valueOf` はローカル名を NCName として検証しない。OpenJDK 25 では空文字列を取得できる。unjw で `valueOf` だけを使う場合に発生していた仮想メソッド呼び出し時の Wasm トラップは修正し、[最小例](../tests/fixtures/QNameValueOfProbe.java) で OpenJDK 25 と一致した。

Image I/O で修正件数に含めなかった報告（2026-12-28 確認）

- [JDK-8164930](https://bugs.openjdk.org/browse/JDK-8164930) は 11 × 3 の WBMP データで `ImageIO.getImageReaders(in).hasNext()` が両方で `true` になった。
- [JDK-6501913](https://bugs.openjdk.org/browse/JDK-6501913) は 60000 × 60000 の画像から 64 × 64 の領域を指定しても OpenJDK 25 が `IllegalArgumentException` を送出する。[ImageReader.getDestination の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/javax/imageio/ImageReader.html#getDestination(javax.imageio.ImageReadParam,java.util.Iterator,int,int))に明記された条件に該当し、unjw では `UnsupportedOperationException` となるため、共通の不具合には含めない。

ZIP ファイルシステム・URI・Cookie で修正件数に含めなかった報告（2026-12-28 確認）

- [JDK-8391336](https://bugs.openjdk.org/browse/JDK-8391336) の複数バージョンの JAR で、unjw は同名のリソースを1件だけ列挙し、指定したバージョン10の内容を返した。[JDK-8386320](https://bugs.openjdk.org/browse/JDK-8386320) の親ディレクトリの更新日時変更後も子ファイルを削除できた。
- [JDK-8241882](https://bugs.openjdk.org/browse/JDK-8241882) は3バイトのエントリで位置40へ移動し、unjw は EOF 後も位置40を維持した。[JDK-8398588](https://bugs.openjdk.org/browse/JDK-8398588) はストリームまたはファイルシステムを閉じた後の読み出しで、unjw は `IOException` またはその派生例外を送出した。いずれも無圧縮と DEFLATE で確認した。
- [JDK-7037120](https://bugs.openjdk.org/browse/JDK-7037120) の相対 URI は unjw で `./a:b` となり、再解析できた。[JDK-8188769](https://bugs.openjdk.org/browse/JDK-8188769) の孤立サロゲートを含む URI の ASCII 変換と [JDK-8393468](https://bugs.openjdk.org/browse/JDK-8393468) の `mailto:` に対する `CookieManager.put` も unjw では例外が発生しなかった。
- [JDK-8075116](https://bugs.openjdk.org/browse/JDK-8075116) の `s://` は両方で拒否した。[URI の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/URI.html#%3Cinit%3E(java.lang.String)) で空の authority の後には空でないパス、クエリ、フラグメントのいずれかが必要なため変更しなかった。

ZIP で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8397563](https://bugs.openjdk.org/browse/JDK-8397563) は、中央ディレクトリで圧縮サイズだけを ZIP64 拡張フィールドに置いた3バイトのエントリで確認した。OpenJDK 25 は `4294967295`、unjw は正しい `3` を返した。4 GiB を超える実ファイルは使用していない。
- [JDK-8241620](https://bugs.openjdk.org/browse/JDK-8241620) の ZIP 内の既存ファイルを `READ` と `CREATE_NEW` で開く例は両方で成功した。[Files.newByteChannel の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/nio/file/Files.html#newByteChannel(java.nio.file.Path,java.util.Set,java.nio.file.attribute.FileAttribute...))では読み取り専用の場合に `CREATE_NEW` を無視するため、変更しなかった。

画像・文字列処理・URL で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8059746](https://bugs.openjdk.org/browse/JDK-8059746) の `DataBufferUShort` に格納した1ビット画像の一括読み出しと [JDK-8068826](https://bugs.openjdk.org/browse/JDK-8068826) の半透明の青を段階的に描くパレット画像は、OpenJDK 25 で例外または透明度の欠落が生じた。unjw では画素値を保持した。[JDK-6244113](https://bugs.openjdk.org/browse/JDK-6244113) の部分画像の横ずれは、1ビット画像の x=3 から切り出した例で両方とも再現しなかった。
- [JDK-8176371](https://bugs.openjdk.org/browse/JDK-8176371) の1022文字に `;;;` を続けた入力で、unjw の `Scanner` は空文字列2個を含む3トークンを返した。
- [JDK-8304384](https://bugs.openjdk.org/browse/JDK-8304384) の `file` URL でホストが null と空文字の場合、unjw では両者は等しく、どちらも `localhost` と異なる。[JDK-8394503](https://bugs.openjdk.org/browse/JDK-8394503) のホスト名を `Ai.invalid` と `Aı.invalid` にした場合も unjw は両者を異なると判定した。報告された推移律違反や等しい URL のハッシュ値の不一致は再現しなかった。

XML で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8263456](https://bugs.openjdk.org/browse/JDK-8263456) の終了要素の名前空間と [JDK-8384828](https://bugs.openjdk.org/browse/JDK-8384828) の XML 1.1 で末尾が `]` の CDATA は、OpenJDK 25 で問題が起きたが unjw では正しく取得できた。
- [JDK-8049842](https://bugs.openjdk.org/browse/JDK-8049842) の連続した CDATA と [JDK-8399583](https://bugs.openjdk.org/browse/JDK-8399583) の接頭辞の再定義は、試した入力では両方で内容が保持された。

数値書式・文字列比較・コレクションなどで修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-6609379](https://bugs.openjdk.org/browse/JDK-6609379) はドイツ語で `u` が `ü` に先行する一方、`u-x` は `ü-x` より後になる。OpenJDK 25 と unjw の両方で報告の順序を確認した。直接比較と照合キーの符号は5組すべてで一致し、ハイフンを含む場合に報告者の希望する順序を優先する根拠が確認できなかったため、照合規則の変更は保留した。
- [JDK-8368161](https://bugs.openjdk.org/browse/JDK-8368161) の `MessageFormat.setFormat(-1, null)` は、unjw では例外メッセージに内部配列の長さが出なかった。
- [JDK-8174722](https://bugs.openjdk.org/browse/JDK-8174722) の `0.0001` を小数2桁に切り上げる例は、unjw では `0.01`。 [JDK-4406815](https://bugs.openjdk.org/browse/JDK-4406815) のフランス語の `aá` と `áA` は unjw では直接比較と照合キー比較の符号が一致した。
- [JDK-8114832](https://bugs.openjdk.org/browse/JDK-8114832) の `ArrayList.remove(-1)` 失敗後の反復と [JDK-8187708](https://bugs.openjdk.org/browse/JDK-8187708) の `Date` と `Instant` の往復（ミリ秒値の最小・最大を含む）は両方で正常だった。
- [JDK-8360575](https://bugs.openjdk.org/browse/JDK-8360575) は `Properties.list` が40文字を超える値を省略する既存動作の文書化を求めており、省略仕様は維持した。

正規表現で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8187080](https://bugs.openjdk.org/browse/JDK-8187080) の貪欲な繰り返しでグループ2は unjw で `d`、[JDK-8187082](https://bugs.openjdk.org/browse/JDK-8187082) の最短一致の例では `null` だった。[JDK-7145888](https://bugs.openjdk.org/browse/JDK-7145888) の `(?=(a))b|\1c` も unjw では `ac` に一致せず、いずれも失敗した分岐のキャプチャが残らなかった。
- [JDK-8187083](https://bugs.openjdk.org/browse/JDK-8187083) の `(?=(\d))|\d` で「4」に全体一致したとき、OpenJDK 25 では先読みのキャプチャー「4」が残ったが、unjw の `group(1)` は null だった。
- [JDK-8179668](https://bugs.openjdk.org/browse/JDK-8179668)・[JDK-8235495](https://bugs.openjdk.org/browse/JDK-8235495) の否定文字クラスでは、両方で補助文字の下位サロゲートだけに一致する現象は出なかった。[JDK-8258119](https://bugs.openjdk.org/browse/JDK-8258119) の `\R{2}` も両方で CRLF 1 組には一致しなかった。

URI の比較で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-6357185](https://bugs.openjdk.org/browse/JDK-6357185) の `s:///path` と `s:/path` は両方で等しい。[Java 25 の URI の説明](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/net/URI.html) が空の authority の前のスラッシュ 2 個を冗長な構文としているため、この比較を維持する。

画像処理で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8336700](https://bugs.openjdk.org/browse/JDK-8336700) は JDK-6886792 と同じ現象。赤のインデックスが OpenJDK 25 では 0、修正済みの unjw では期待どおり 1 になった。
- [JDK-6357404](https://bugs.openjdk.org/browse/JDK-6357404) と [JDK-8180502](https://bugs.openjdk.org/browse/JDK-8180502) は BGR 画像の 1 成分だけを選択した子ラスタへの書き込みで確認した。OpenJDK ではどちらも 0 のまま、unjw では `LookupOp` の変換結果が 44、`AffineTransformOp` の恒等変換結果が 11 で正しかった。
- [JDK-6410245](https://bugs.openjdk.org/browse/JDK-6410245) は両方で `EDGE_ZERO_FILL` により既存の出力画像の隅が 0 になった。[JDK-4713678](https://bugs.openjdk.org/browse/JDK-4713678) と [JDK-6896694](https://bugs.openjdk.org/browse/JDK-6896694) の `RescaleOp` は両方で、倍率 1 個の場合にアルファ値 255 を維持し、アルファの倍率を 0 と指定した場合は 0 になった。

配列・正規表現・書式などで修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8167658](https://bugs.openjdk.org/browse/JDK-8167658) は NaN を混ぜた 9,999 要素の配列で両方とも `sort` と `parallelSort` の結果が一致した。[JDK-8249446](https://bugs.openjdk.org/browse/JDK-8249446) の補助文字 U+1D434 も両方で `CANON_EQ` 付きのコンパイルと照合に成功した。
- [JDK-8384082](https://bugs.openjdk.org/browse/JDK-8384082) の補助文字と結合記号の例で、両方とも既定の `\b` は境界を返さない。unjw はサロゲートペアをまとめて逆走査しており、[JDK-8384137](https://bugs.openjdk.org/browse/JDK-8384137) の修正により漢字の場合も同じ判定になる。
- [JDK-6737842](https://bugs.openjdk.org/browse/JDK-6737842) は両方で `Properties.load` が行末の不完全な Unicode エスケープを拒否し、ファイル末尾の単独のバックスラッシュから余分な文字が生じなかった。
- [JDK-7086649](https://bugs.openjdk.org/browse/JDK-7086649) の `%.0g` でのゼロの書式化は両方で `0`、[JDK-5063466](https://bugs.openjdk.org/browse/JDK-5063466) の大文字変換はトルコ語指定の `%S` で `i` が `İ` になった。[JDK-8294853](https://bugs.openjdk.org/browse/JDK-8294853) のオフセット付き日時も両方でエポック秒が -3600 になった。

コレクションなどで修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8399846](https://bugs.openjdk.org/browse/JDK-8399846) は unjw の `CopyOnWriteArrayList.reversed().toArray(a)` が十分な長さの配列を再利用した。[JDK-8187537](https://bugs.openjdk.org/browse/JDK-8187537) も unjw のキャプチャー開始位置は 5 で正しかった。[JDK-8306866](https://bugs.openjdk.org/browse/JDK-8306866) は同一セグメント内の異なる範囲を比較し、両方で先頭の不一致を検出できた。
- [JDK-8148463](https://bugs.openjdk.org/browse/JDK-8148463)・[JDK-8261865](https://bugs.openjdk.org/browse/JDK-8261865) の `Collectors.toMap` での null 値の拒否は両方で再現した。報告へのコメントでマップ間の一貫性を考慮した意図的な挙動と説明されているため変更しない。

正規表現・Java 2D・ZIP で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8027747](https://bugs.openjdk.org/browse/JDK-8027747)・[JDK-8061735](https://bugs.openjdk.org/browse/JDK-8061735) の所有的量指定子によるキャプチャーの残存と [JDK-8238652](https://bugs.openjdk.org/browse/JDK-8238652) の巨大な繰り返し回数による例外は unjw で再現しなかった。[JDK-8029966](https://bugs.openjdk.org/browse/JDK-8029966)・[JDK-7066670](https://bugs.openjdk.org/browse/JDK-7066670)・[JDK-6919621](https://bugs.openjdk.org/browse/JDK-6919621) の補助文字や選択肢を含む検索は両方で期待どおりだった。
- [JDK-4797592](https://bugs.openjdk.org/browse/JDK-4797592) の二次曲線の交差判定、[JDK-4509292](https://bugs.openjdk.org/browse/JDK-4509292) の反復終了後のセグメント取得、[JDK-6514553](https://bugs.openjdk.org/browse/JDK-6514553) の再帰上限 `Integer.MAX_VALUE` の指定は unjw で報告の現象が出なかった。
- [JDK-8303503](https://bugs.openjdk.org/browse/JDK-8303503) の ZIP ファイルシステムで作成した `äöß/` は、unjw ではローカルヘッダーの UTF-8 フラグが立っていた。

XML 関連で修正件数に含めなかった報告（2026-12-27 確認）

- [JDK-8399581](https://bugs.openjdk.org/browse/JDK-8399581)・[JDK-8281943](https://bugs.openjdk.org/browse/JDK-8281943) の先頭がコロンの要素名・属性名は、名前空間ありの unjw で拒否できた。[JDK-6936001](https://bugs.openjdk.org/browse/JDK-6936001) の XPath 式 `--3` も 3 に評価できた。[JDK-8145894](https://bugs.openjdk.org/browse/JDK-8145894) の StAX イベントは宣言された文字コードを返した。
- [JDK-6618935](https://bugs.openjdk.org/browse/JDK-6618935) の `XMLVersion` 判定と [JDK-8081650](https://bugs.openjdk.org/browse/JDK-8081650) の処理命令の順序は OpenJDK 25 では正常だった。unjw では別途、XML 1.0 と 1.1 の機能判定が偽になり、LS シリアライズで DOCTYPE が欠落する差分を観測した。
- [JDK-6715402](https://bugs.openjdk.org/browse/JDK-6715402) の日付付き `T24:00:00` は両方で翌日の 0 時になった。[JDK-8043742](https://bugs.openjdk.org/browse/JDK-8043742) の日付なしの `24:00:00` は [XML Schema の time 型](https://www.w3.org/TR/xmlschema11-2/#time) に従い `00:00:00` として扱う。

### 調査範囲と残件の読み方

2026-12-26 に [JDK Bug System](https://bugs.openjdk.org/) で次の条件により公開報告を取得した。表の件数は一覧を取得した件数で、本文の確認済み件数や unjw で修正が必要な件数ではない。

```text
project = JDK AND issuetype = Bug AND resolution is EMPTY
AND component in (core-libs, client-libs, security-libs, xml, other-libs, core-svc, globalization)
```

| コンポーネント | 未解決報告数 |
| --- | ---: |
| client-libs | 4,284 |
| core-libs | 1,865 |
| security-libs | 246 |
| core-svc | 214 |
| xml | 149 |
| globalization | 16 |
| other-libs | 14 |
| 重複を除いた合計 | 6,788 |

[core-libs の調査記録](ISSUES_OpenJDK_core-libs.tsv)には、上記の 1,865 件のうち、調査開始時にこの文書に番号のなかった 1,665 件から、件名で試験・文書・特定 OS 関連などを除いた 1,157 件を固定して記録する。2026-12-28 に全番号を未解決報告の一覧と再照合した。「未調査」「要精査」「検証中」「修正候補」は残件に含める。「修正候補」は現象または原因を特定した報告で、実行確認の有無は根拠欄に記す。「該当経路なし」は実装の確認による判定で、実行して再現しなかったものとは区別する。

2026-12-28 にこの 1,157 件の判定を終え、修正候補をすべて処理した。内訳は修正済み 56 件、再現せず 22 件、対応不要 100 件、該当経路なし 372 件、対象外 607 件。修正済みの 56 件は上の修正表に含む。件名による除外、報告本文や実装の確認、両環境での実行確認のいずれを行ったかは調査記録に記載した。

[JDK-8204520](https://bugs.openjdk.org/browse/JDK-8204520) と [JDK-8265834](https://bugs.openjdk.org/browse/JDK-8265834) は、JBS のコメントに従い Java 9 以降のクリップ境界を維持した。調査中に確認した unjw 固有の縮小描画の不具合は別に修正した。以前はクリップを外しても線と矩形が消えた。[描画試験](../tests/fixtures/GraphicsThinStrokeProbe.java)で、縮小後の端点と矩形の四辺、Java 8 とそれ以降で異なる境界を確認した。この2件は OpenJDK と共通の修正数には含めていない。

OpenJDK 25 で再現せず unjw だけで確認した描画のずれも修正した。[JDK-4404179](https://bugs.openjdk.org/browse/JDK-4404179)、[JDK-6294396](https://bugs.openjdk.org/browse/JDK-6294396)、[JDK-6526795](https://bugs.openjdk.org/browse/JDK-6526795)、[JDK-6694701](https://bugs.openjdk.org/browse/JDK-6694701) は、細線の曲線近似と大きな平行移動を扱う際の精度を改善した。[拡大描画の試験](../tests/fixtures/ScaledStrokeProbe.java)で確認した。[JDK-6666106](https://bugs.openjdk.org/browse/JDK-6666106) は文字位置に整数の移動量を加えた後で浮動小数点へ変換する。[画像と座標の試験](../tests/fixtures/ImageRangeProbe.java)で確認した。これらは共通の不具合件数に含めていない。

[JDK-5061425](https://bugs.openjdk.org/browse/JDK-5061425) の調査では、小さな菱形を一度に描いた場合と辺ごとに描いた場合に unjw でだけ画素差が出た。整数座標の辺を同じ規則で描くようにし、[2～16 画素の比較](../tests/fixtures/GraphicsPolygonProbe.java)で一致を確認した。

[JDK-4253189](https://bugs.openjdk.org/browse/JDK-4253189) の調査では、同心の扇形の差を描くと unjw で内側に線が残った。重なる直線部分を分割してから差を取り、[二つの開始角での試験](../tests/fixtures/LargeArcProbe.java)で内側の余分な画素が 37・45 からともに 0 に減った。開始角 18 度では輪郭の総画素数に 1 画素の差がある。

[JDK-8393011](https://bugs.openjdk.org/browse/JDK-8393011)、[JDK-8266283](https://bugs.openjdk.org/browse/JDK-8266283) の調査では、フォントと描画先のどちらを回転するかで unjw の画素が異なった。回転前の文字位置に描画先の変換とフォントの回転をまとめて適用した。[文字の回転試験](../tests/fixtures/RotatedGlyphProbe.java)と、元の試験のうち 45 度と 90 度について、アンチエイリアスの有無を変えた比較と境界の検査に合格した。

ブラウザの AWT では、以下も修正した。OpenJDK 25 と unjw の両方で再現した件数には含めていない。

- [JDK-6206277](https://bugs.openjdk.org/browse/JDK-6206277) と [JDK-6289864](https://bugs.openjdk.org/browse/JDK-6289864) は OpenJDK 25.0.2 の Xvfb 上で再現しなかった。[既定のフォーカス移動方針](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/java/awt/KeyboardFocusManager.html#setDefaultFocusTraversalPolicy(java.awt.FocusTraversalPolicy))を Frame、Window、Dialog の生成時に保存するよう unjw を修正した。異なる種類のウィンドウに続けて Frame を生成すると型変換で停止する問題も修正し、[生成前後の方針と移動先](../tests/fixtures/BrowserFocus.java)を確認した。
- [JDK-8016266](https://bugs.openjdk.org/browse/JDK-8016266) の Ubuntu Unity 環境は未検証。[BrowserWindowState](../tests/fixtures/BrowserWindowState.java) で最大化した Frame を最小化し、復元後に直前のボタンにフォーカスが戻ることを Chromium で確認した。画面の中央位置や最大化領域の取得時に別パッケージの非公開メソッドを呼んでいた unjw 固有のアクセス違反も修正した。
- [JDK-6565757](https://bugs.openjdk.org/browse/JDK-6565757) の旧ツールキット間の差は未検証。ブラウザで KeyListener のない TextField にも Enter の修飾キーを伝えるようにした。[BrowserInput](../tests/fixtures/BrowserInput.java) で IME 確定後の Shift+Enter と通常の Enter がそれぞれ 1 と 0 を通知することを確認した。
- [JDK-7188058](https://bugs.openjdk.org/browse/JDK-7188058) と [JDK-8361109](https://bugs.openjdk.org/browse/JDK-8361109) の背景色について、未指定の読み取り専用欄は SystemColor.control を使い、編集可能に戻すと親の色を継承する。[BrowserInput](../tests/fixtures/BrowserInput.java) で明示した色や null の指定も検証した。OpenJDK 25 の API 検査は Xvfb で成功し、元の OS 上の画面表示は未検証。
- [JDK-8273561](https://bugs.openjdk.org/browse/JDK-8273561) と [JDK-8168389](https://bugs.openjdk.org/browse/JDK-8168389) の元の環境は未検証。[BrowserFocus](../tests/fixtures/BrowserFocus.java) では 2 回のドラッグ後の最初のクリックが 3 回目と数えられた。ドラッグしたボタンの余分なクリックを抑制し、Chromium で続く 2 回のクリックが 1、2 と数えられることを確認した。
- [JDK-8024487](https://bugs.openjdk.org/browse/JDK-8024487) は元の Windows での動作は未検証。[BrowserWindowState](../tests/fixtures/BrowserWindowState.java) でフォーカスを受け取らない窓を最小化した際に、別の窓のボタンがフォーカスを失わないようにした。
- [JDK-6316439](https://bugs.openjdk.org/browse/JDK-6316439) は OpenJDK 25 の Xvfb で、表示済みの空の TextArea に 3 文字ずつ追加してもカーソル位置が 0 のままだった。unjw の修正前はソースで同じ問題を確認した。修正後は [BrowserText](../tests/fixtures/BrowserText.java) でカーソルが 3、6 と末尾を追い、選択中の追加では選択範囲が維持されることを確認した。
- [JDK-6849364](https://bugs.openjdk.org/browse/JDK-6849364) では、最小化中のフォーカス再要求を拒否し、手前に残った操作可能な窓へ移した。
- [JDK-6754632](https://bugs.openjdk.org/browse/JDK-6754632)、[JDK-8398059](https://bugs.openjdk.org/browse/JDK-8398059)、[JDK-8058813](https://bugs.openjdk.org/browse/JDK-8058813)、[JDK-8055824](https://bugs.openjdk.org/browse/JDK-8055824) に関連して、モーダルダイアログを閉じた後、新しく表示された窓にフォーカスが戻るようにした。[BrowserWindowFocus](../tests/fixtures/BrowserWindowFocus.java) で所有者を変えた 4 例と最小化を確認した。全報告と同じ OS や所有関係での検証は行っていない。
- [JDK-8335453](https://bugs.openjdk.org/browse/JDK-8335453)、[JDK-8055833](https://bugs.openjdk.org/browse/JDK-8055833)、[JDK-8079069](https://bugs.openjdk.org/browse/JDK-8079069)、[JDK-8394322](https://bugs.openjdk.org/browse/JDK-8394322) では、列挙用の一覧が破棄済みの窓を保持し続けていた。[BrowserWeakFrames](../tests/fixtures/BrowserWeakFrames.java) で親を保持した場合の子の回収、破棄した窓と部品の回収、非表示の窓の維持と再表示を検証した。
- [JDK-8348248](https://bugs.openjdk.org/browse/JDK-8348248)、[JDK-6354784](https://bugs.openjdk.org/browse/JDK-6354784) では、別のボタンにフォーカスを残したまま選択した行を表示し、フォーカス不可の欄でもマウスで選択できるようにした。[BrowserWindowInput](../tests/fixtures/BrowserWindowInput.java) で Java に伝わる選択範囲も検査する。
- [JDK-8301738](https://bugs.openjdk.org/browse/JDK-8301738)、[JDK-8202885](https://bugs.openjdk.org/browse/JDK-8202885) では所有元のタイトルを押したとき、最後に使った装飾なしの子ウィンドウへフォーカスを戻した。
- [JDK-6435408](https://bugs.openjdk.org/browse/JDK-6435408) では、親を再表示したときに二つのモーダル子のうち先に復元した子が後の子を待たせていた。すべての子を復元してから入力待ちを開始する。
- [JDK-4320689](https://bugs.openjdk.org/browse/JDK-4320689)、[JDK-8067780](https://bugs.openjdk.org/browse/JDK-8067780)、[JDK-8376044](https://bugs.openjdk.org/browse/JDK-8376044) では、モーダル表示時に背後の部品へのマウス離脱通知が抜けていた。[BrowserWindowInput](../tests/fixtures/BrowserWindowInput.java) で、表示前に押したボタンからの離脱と、閉じた後の所有元への再入場を確認した。
- [JDK-8193551](https://bugs.openjdk.org/browse/JDK-8193551)、[JDK-8372640](https://bugs.openjdk.org/browse/JDK-8372640) では、子ダイアログが所有元より手前になるようにし、ボタンを横切る際に親への入退場も通知した。[BrowserWindowStack](../tests/fixtures/BrowserWindowStack.java) は二つのモーダル子の復元も検査する。
- [JDK-8054325](https://bugs.openjdk.org/browse/JDK-8054325) の macOS 上の Swing 操作は未検証。ブラウザの AWT では、ドロップ先が選んだ操作を保持せず、要求された移動を送信元にそのまま返していた。[BrowserTransfer](../tests/fixtures/BrowserTransfer.java) で移動要求をコピーとして受け付けた場合と、取り消した場合の通知を検査した。WebSocket と Chromium の両方で転送を確認した。
- [JDK-5101912](https://bugs.openjdk.org/browse/JDK-5101912) の Windows 固有の挙動は未検証。ブラウザではフォーカスを受け取らない部品もドラッグ中はポインターを捕捉し、領域外の移動を受け取れるようにした。
- [JDK-6183805](https://bugs.openjdk.org/browse/JDK-6183805) と [JDK-8043771](https://bugs.openjdk.org/browse/JDK-8043771) の Windows・Motif と Linux の差は未検証。unjw ではボタンのクリック時に修飾キーが失われていた。ボタンとリストの操作を ActionEvent のマスクに変換し、[Chromium 試験](../tests/fixtures/browser_dom.cjs)で Shift クリック、直後の通常クリック、リストの Shift+Enter と領域外のドラッグを確認した。

[AWT・Swing・2D などの調査記録](ISSUES_OpenJDK_client-libs.tsv)には、2026-12-28 に JBS から取得した client-libs の未解決 Bug 4,284 件から、既存の記録と重複する 55 件を除いた 4,229 件を収録した。2026-12-29 に残っていた 393 件を JBS で再照合し、いずれも未解決であることを確認した。同日、収録した全件の判定を終えた。

| 分野 | 収録 | 修正済み | 再現せず | 対応不要 | 該当経路なし | 対象外 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| - | 103 | 2 | 3 | 2 | 50 | 46 |
| 2d | 1025 | 21 | 161 | 84 | 558 | 201 |
| demo | 31 | 0 | 0 | 0 | 9 | 22 |
| java.awt | 1531 | 44 | 169 | 66 | 925 | 327 |
| java.awt:i18n | 30 | 0 | 0 | 0 | 27 | 3 |
| java.beans | 72 | 4 | 13 | 16 | 23 | 16 |
| javax.accessibility | 88 | 15 | 0 | 2 | 49 | 22 |
| javax.imageio | 126 | 9 | 42 | 9 | 45 | 21 |
| javax.sound | 100 | 1 | 5 | 3 | 72 | 19 |
| javax.swing | 1123 | 273 | 130 | 150 | 323 | 247 |
| 合計 | 4229 | 369 | 523 | 332 | 2081 | 924 |

「再現せず」は試した条件で報告の現象を確認できなかったものを指す。元の OS・機材・添付ファイルが揃わず代替条件で確認した場合は、その範囲を各行に記載した。unjw 固有の問題を別途修正した場合も、OpenJDK 側で再現しなかったものは「再現せず」に含めた。判定には再現試験のほか、報告本文と実装、[BeanProperty の仕様](https://docs.oracle.com/en/java/javase/26/docs/api/java.desktop/java/beans/BeanProperty.html)などの照合を用いた。

[JDK-7021690](https://bugs.openjdk.org/browse/JDK-7021690) では、OpenJDK 25 の AccessibleRole.toDisplayString が日本語で 7 件のキーをそのまま返し、英語でも editbar などが単語に分かれなかった。unjw の変更前の挙動は辞書とフォールバック処理をソースで確認した。変更後は [8 種類の役割名](../tests/fixtures/AccessibleRoleNameProbe.java)を英語・日本語で確認し、Java 8・11・17・21・25 の各設定で成功した。

JDK-8047708 と JDK-8401068 は、参照 JDK 25 と同じ結果を期待する `compare-component-sample-model.sh` と `compare-image-readers.sh` のグレー透過キーの比較で差が出る。画素間隔を 4 に保つことと、透過キーに一致した画素が透明になることは、[画像モデル](../tests/fixtures/OpenJdkImageModelProbe.java)と [PNG の透過キー](../tests/fixtures/PngGrayKeyProbe.java)の専用試験で確認した。

PNG の[透過色](../tests/fixtures/PngGrayKeyProbe.java)・[標準メタデータ](../tests/fixtures/PngAlphaMetadataProbe.java)と [BMP の色数](../tests/fixtures/BmpPaletteSizeProbe.java)は unjw で検証した。同梱 Swing の[回帰試験](../tests/fixtures/OptionalSwingRegressions.java)は JDK 25 の java.desktop に同梱 JAR を適用して実行した。

[セキュリティ・XML・管理 API などの調査記録](ISSUES_OpenJDK_other-libs.tsv)には、2026-12-28 に security-libs、xml、core-svc、globalization、other-libs を再検索した 639 件から、既に調査記録に番号があった 22 件を除いた 617 件を収録した。概算の約 347 件よりも広く、デバッガー・ツール、試験や文書の報告も除外理由を追えるように残した。「要精査」の確認事項は次に調べる内容で、再現を確認した件数には数えない。

| 分野 | 一次分類 | 対象外 | 該当経路なし | 対応不要 | 再現せず | 修正済み | 検証中 | 要精査 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| security-libs | 246 | 109 | 112 | 8 | 13 | 4 | 0 | 0 |
| xml | 127 | 40 | 28 | 16 | 34 | 9 | 0 | 0 |
| core-svc | 214 | 193 | 18 | 1 | 0 | 2 | 0 | 0 |
| globalization | 16 | 6 | 1 | 1 | 6 | 2 | 0 | 0 |
| other-libs | 14 | 14 | 0 | 0 | 0 | 0 | 0 | 0 |
| 合計 | 617 | 362 | 159 | 26 | 53 | 17 | 0 | 0 |

今回の要精査 86 件は、修正済み 11 件、再現せず 37 件、該当経路なし 27 件、対応不要 9 件、対象外 2 件となった。上表の修正済み 17 件には先行調査の 6 件も含む。各報告の判定は表の根拠欄に記した条件に限る。公開 API の再現試験に加え、対応する処理がない場合などはソースを照合した。報告中のすべての環境や派生ケースの実行を意味しない。

[XML 宣言](../tests/fixtures/XmlDeclarationProbe.java)、[SAX 実体](../tests/fixtures/SaxSubsetProbe.java)、[モニター再取得](../tests/fixtures/MonitorReentryProbe.java)、[サービス別名](../tests/fixtures/ProviderAliasProbe.java)、[入力フィルター](../tests/fixtures/SignedObjectFilterProbe.java)、[鍵と証明書](../tests/fixtures/KeyStoreChainProbe.java)の回帰試験を追加した。同じ名前空間を指定した複数のスキーマは、[SchemaFactory.newSchema](https://docs.oracle.com/en/java/javase/25/docs/api/java.xml/javax/xml/validation/SchemaFactory.html) が先頭だけを採用する処理を許容する。

[メモリー使用量](../tests/fixtures/MemoryUsageNullProbe.java)、[XML カタログ](../tests/fixtures/CatalogNullSystemProbe.java)、[XSLT の接頭辞](../tests/fixtures/StylesheetPrefixProbe.java)、[空白規則の優先順位](../tests/fixtures/StylesheetSpaceProbe.java)、[照合順と夏時間名](../tests/fixtures/RegionalOrderProbe.java)は [基本ライブラリ試験](../tests/check-core-library-bugs.sh)に含む。オーストラリア英語の米ドル記号は [CLDR 47](https://github.com/unicode-org/cldr/blob/release-47/common/main/en_AU.xml) の通常表記 USD と一致した。SAX で致命的エラーの後に終了通知がない件は [ContentHandler.endDocument](https://docs.oracle.com/en/java/javase/25/docs/api/java.xml/org/xml/sax/ContentHandler.html#endDocument())、XPath で先頭の `//` が文書全体を検索する件は [XPath 1.0 §2.5](https://www.w3.org/TR/1999/REC-xpath-19991116/#path-abbrev) を参照した。

[JDK-4629315](https://bugs.openjdk.org/browse/JDK-4629315) は対応不要と判定した。両環境でログの追記後に XML 宣言が 2 つできた。[FileHandler の追記指定](https://docs.oracle.com/en/java/javase/25/docs/api/java.logging/java/util/logging/FileHandler.html) は既存ファイルへの追記を指定し、既存文書との統合を保証しない。単一の XML 文書にするには以前の終了タグを書き換える必要があり、既存ログの内容を変えるため、追記の仕様を優先した。

件数は報告番号単位で数える。修正済みのうち、末尾が `!` のディレクトリを含む JAR URL に関する [JDK-8295392](https://bugs.openjdk.org/browse/JDK-8295392) と [JDK-4523159](https://bugs.openjdk.org/browse/JDK-4523159) は同じ URL 生成処理で対応した。

2026-12-28 の追加確認では、OpenJDK 25.0.2 と既存の unjw CLI の Java 25 設定を使用した。「再現せず」は試した入力に限った判定である。

- [JDK-8178144](https://bugs.openjdk.org/browse/JDK-8178144) と [JDK-6368019](https://bugs.openjdk.org/browse/JDK-6368019) の元ファイルは入手できなかった。代わりに UTF-8 の 7,029 行を読み、7,025 行目に置いた長い行の末尾まで両環境で確認した。不正なバイトを入れると、両環境で `Scanner(File, ...)` は `ioException()` に復号エラーを記録して途中で終了した。
- [JDK-8203458](https://bugs.openjdk.org/browse/JDK-8203458) と [JDK-7063932](https://bugs.openjdk.org/browse/JDK-7063932) では、正規表現が一致しない入力で unjw がいずれも `false` を返した。OpenJDK は各 14 秒で打ち切ったため、無限ループかどうかは未確認。

例えば `client-libs` だけで AWT 1,533 件、Swing 1,135 件、2D 1,056 件がある。`core-svc` は管理 API の調査のために含めたが、デバッガー関連の報告も含む。テスト・文書のみの問題、特定 OS やネイティブ実装に依存する問題、同じ原因の重複報告、unjw で再現しないものを個別に判定する必要がある。上の修正表にない報告の調査は完了していない。例えば [JDK-7057226](https://bugs.openjdk.org/browse/JDK-7057226) は楕円の外接矩形の左上を中心と見なした報告であり、修正対象から除外した。

### 日時書式の未実装により異なる例外が発生した報告

[JDK-8193877](https://bugs.openjdk.org/browse/JDK-8193877) の `DateTimeFormatter.ofPattern("pdQ")` は OpenJDK 25 で書式を作成するときに `ClassCastException` になる。変更前の unjw は書式文字が未対応で `IllegalArgumentException` になっていたため、上記の 165 項目と分けて記録する。

unjw は `p` の個数で次のフィールドの幅を指定し、`Q` と `q` で四半期を扱う。例えば 4 月 7 日を `pdQ` で書式化すると `72` になる。解析すると日は 7、四半期は 2 となる。幅を超える 2 桁の日には `DateTimeException` を送出する。四半期の長い名称は日本語・英語・ドイツ語・フランス語に対応し、ほかの言語では `Q1` などの略称を使う。[日時書式の回帰試験](../tests/fixtures/OpenJdkPaddingProbe.java)も上記のスクリプトで実行する。


### LocalTime の時刻書式（unjw 固有）

[JDK-8079447](https://bugs.openjdk.org/browse/JDK-8079447) の再現例で、OpenJDK 25 は `LocalTime` のナノ秒を保持した。変更前の unjw は `%1$tH:%1$tM:%1$tS.%1$tN` で `IllegalFormatConversionException` を送出したため、共通の不具合の集計からは除外した。

`String.format`、`Formatter`、`printf` は日付やタイムゾーンを補わず、午前 0 時からのナノ秒数を使う。`LocalTime.of(1, 2, 3, 4)` の `%tT.%<tN` は `01:02:03.000000004` になる。日付・タイムゾーン・エポック時刻を必要とする変換は引き続き拒否する。[回帰試験](../tests/fixtures/LocalTimePrintfProbe.java)は [標準ライブラリの試験](../tests/check-core-library-bugs.sh)で実行する。

## OpenJDK の報告を基に修正した標準ライブラリの不具合

以下の 15 件は unjw で現象を確認し、標準ライブラリの実装を修正した。OpenJDK 側での修正状況は各報告を参照。

| 報告 | 再現条件と修正前の現象 | unjw の修正後の動作 |
| --- | --- | --- |
| [JDK-8393499](https://bugs.openjdk.org/browse/JDK-8393499) | `URI.compareTo` でポート省略と `2147483647` を比較すると、引数を入れ替えても負になる。 | 差の計算でオーバーフローを防ぎ、ポート省略を小さい方とする。 |
| [JDK-8351983](https://bugs.openjdk.org/browse/JDK-8351983) | `HttpCookie.parse` で Expires が先にあると、後続の Max-Age を無視する。 | 属性の順序によらず Max-Age を優先する。 |
| [JDK-8380549](https://bugs.openjdk.org/browse/JDK-8380549) | 解釈できない Expires を持つ Cookie が即座に期限切れになる。 | 不正な属性を無視する。Max-Age もなければセッション Cookie とし、正しく解釈できる過去の日付は期限切れとする。 |
| [JDK-8394316](https://bugs.openjdk.org/browse/JDK-8394316) | `Channels.newInputStream` でファイル末尾より先から `skip(1)` すると、位置が戻り負の値を返す。 | 位置を保って 0 を返す。 |
| [JDK-8394544](https://bugs.openjdk.org/browse/JDK-8394544) | `Collections.rotate` に長さ 100 の連結リストと `Integer.MIN_VALUE` を渡すと回転方向を誤る。 | 距離をリスト長で正規化してから分割位置を求める。元の添字 48 の要素が先頭になる。 |
| [JDK-8367901](https://bugs.openjdk.org/browse/JDK-8367901) | `Calendar.roll` で時を一周させると、さらに 1 時間ずれる。 | `HOUR` の 12 の倍数と `HOUR_OF_DAY` の 24 の倍数では時刻を変えない。 |
| [JDK-8310232](https://bugs.openjdk.org/browse/JDK-8310232) | Java 8～21 設定でマイクロ秒刻みの `Clock` の `millis()` がゼロ除算を起こす。 | Java 25 設定と同様に元の時計のミリ秒値を返す。 |
| [JDK-8387253](https://bugs.openjdk.org/browse/JDK-8387253) | `Locale` が 4～8 文字の言語の直後にも拡張言語を認める。 | `abcd-abc-US` を `forLanguageTag` では `abcd` まで読み、`Builder.setLanguageTag` では位置 5 で拒否する。 |
| [JDK-8387185](https://bugs.openjdk.org/browse/JDK-8387185) | 数字の拡張キーを持つ言語タグが途中で切れ、`Builder.setExtension` も失敗する。 | 英字と数字の両方を解析、コピー、列挙、再出力できる。私用部分の数字はキーとして扱わない。 |
| [JDK-8387455](https://bugs.openjdk.org/browse/JDK-8387455) | `Locale.Builder.setLocale` が、互換用の拡張を取り除いた `ja_JP_JP` などの不正なバリアントを黙って捨てる。 | 旧形式の互換条件をすべて満たすときだけ特別扱いする。 |
| [JDK-8387261](https://bugs.openjdk.org/browse/JDK-8387261) | `Locale.LanguageRange` が重みとして NaN を受け入れる。 | 0 以上 1 以下の値に限定し、NaN は `IllegalArgumentException` とする。 |
| [JDK-8393247](https://bugs.openjdk.org/browse/JDK-8393247) | Java 17 以降の `Pattern` で、絵文字の間にゼロ幅接合子が二つ続いても一つの書記素になる。 | Unicode の境界規則 GB11 に従い、`\X` と `\b{g}` で正しい連結と接合子の重複を区別する。 |
| [JDK-8369181](https://bugs.openjdk.org/browse/JDK-8369181) | `InflaterOutputStream.finish()` の後に書き込むと、終了済みの `Inflater` にアクセスして実行時例外が起こる。 | 内部で生成した `Inflater` の終了後は `IOException` を送出する。呼び出し元が渡したものは引き続き使える。 |
| [JDK-8394567](https://bugs.openjdk.org/browse/JDK-8394567) | `Properties` の XML 保存と再読込で空白、タブ、改行だけが異なるキーが同一になり、値の CR も変わる。 | XML の正規化で変わる文字を文字参照で保存し、[5 個のキーと値](../tests/fixtures/PropertiesXmlWhitespaceProbe.java)を UTF-8、UTF-16、US-ASCII で保持する。 |
| [JDK-8362427](https://bugs.openjdk.org/browse/JDK-8362427) | Java 11 以降の `ModuleDescriptor.Version` で `1` と `1.0.0` が等しくてもハッシュ値が異なり、`HashSet` で検索に失敗する。 | [バージョンと requires 指令](../tests/fixtures/ModuleVersionHashProbe.java)のハッシュ計算でも数値の先頭のゼロと各部分の末尾のゼロ要素を無視する。 |

[回帰試験](../tests/check-core-library-bugs.sh)は JDK 25 の `javac` でコンパイルし、unjw の Java 8・11・17・21・25 設定のうち各試験に該当する版で実行する。[共通の試験クラス](../tests/fixtures/CoreLibraryBugsProbe.java)では同じファイル位置での [JDK-8392974](https://bugs.openjdk.org/browse/JDK-8392974) も検査する。こちらは修正前から `available()` が 0 を返していたため、修正件数には含めていない。

```sh
tools/low-load cargo build --offline --locked --bin unjw
tools/low-load bash tests/check-core-library-bugs.sh
```

上記の 5 設定で、修正した不具合の検査 72 件と `available()` の確認 5 件がすべて成功した。既存の JVM 比較では `-Dunjw.reference=true` を参照 JVM だけに渡し、上記の既知の差をカレンダー、時計、ロケール、Cookie の該当箇所で補正する。回帰試験は unjw の戻り値、例外、保存前後の同一性を直接検査する。

[JDK-8308391](https://bugs.openjdk.org/browse/JDK-8308391) の調査では、横スクロール後にキャレットが描かれなくなる unjw 固有の現象を確認した。描画範囲を復元し、Xvfb 上で 14 回の観測中、点滅が表示状態の 7 回すべてでキャレットの画素を確認した。

## 同梱の Swing ライブラリで修正した不具合

OpenJDK 25.0.2 を基にした `unjw-swing.jar` で次の 310 件を再現した。[回帰試験](../tests/fixtures/OptionalSwingRegressions.java)は JDK 25 の `java.desktop` にビルドした JAR を適用し、ヘッドレスで実行した。通知処理、HTML、キャレットの点滅、ディレクトリ更新の検証では、試験時のみ `--add-opens` で `javax.swing`、`javax.swing.text.html`、`javax.swing.text`、`javax.swing.plaf.basic` を開いた。[ダイアログ試験](../tests/fixtures/OptionalSwingDialogs.java)は Xvfb で別途実行した。[キー操作試験](../tests/fixtures/OptionalSwingKeys.java)も Xvfb で実行した。2026-12-29 に `tools/low-load bash tests/compare-optional-java.sh swing` でこれらの試験と Swing モデルの比較がすべて成功した。

| 報告 | 再現条件と修正前の現象 | 修正後の動作 |
| --- | --- | --- |
| [JDK-6724193](https://bugs.openjdk.org/browse/JDK-6724193) | HTML の非同期読み込み中にルートビューからサイズを変更すると、レイアウト用配列と子の数がずれて例外が発生する。 | 非同期文書のルートビューでサイズ設定と所要寸法の取得中に読み取りロックを保持した。読み込みを遅らせた試験で両環境とも 3 回中 3 回失敗し、修正後は 5 回とも完了した。 |
| [JDK-6523423](https://bugs.openjdk.org/browse/JDK-6523423) | 既定の文字コードが UTF-16 のとき、ASCII で記述した外部 CSS の規則が読み込まれない。 | ASCII の CSS を読めない既定文字コードのときは UTF-8 を使用する。既定が UTF-16 と UTF-8 の両方で規則を取得できた。 |
| [JDK-4803953](https://bugs.openjdk.org/browse/JDK-4803953) | Motif の最小化した内部フレームでアイコンの文字部分をクリックしてもメニューが開かない。 | 文字部分の左クリックでもシステムメニューを開く。メニュー表示でクリック数が途切れた場合にも同じ場所でのダブルクリックで復元でき、画像部分の操作も維持した。 |
| [JDK-6594760](https://bugs.openjdk.org/browse/JDK-6594760) | Nimbus のメニュー項目でニーモニックの下線が J の下端と重なり、I と区別しにくくなる。 | Nimbus のメニュー項目でグリフの下端を測り、文字と重ならない位置まで下線を下げる。 |
| [JDK-6458091](https://bugs.openjdk.org/browse/JDK-6458091) | HTML フォームのチェック印が JEditorPane の印刷から消える。 | ComponentView のラッパーを JComponent に変更し、表示用のピアがない印刷用の階層でも描画する。Xvfb で選択前後の差が画面・印刷とも 20 画素になった。 |
| [JDK-4368107](https://bugs.openjdk.org/browse/JDK-4368107) | 表の標準セル編集欄でヘブライ語とアラビア語の混在した文字の下端が欠ける。 | JDK-4478121 と同じ編集欄の描画調整で、Metal の報告例の文字の画素数が高さに余裕のある欄と一致した。 |
| [JDK-4761612](https://bugs.openjdk.org/browse/JDK-4761612) | 段落と先頭文字の方向が逆のとき、左右キーで折り返しを越えると前後の行が逆になる。行頭の余白を押すと先頭の逆向きの文字列の後に挿入される。 | 折り返しでは段落・文書の書字方向を優先し、行頭の余白は段落の先頭に対応させた。左右両方向で先頭と次段落への挿入を確認。単語単位の移動は次・前の単語を文書順にたどる既存動作を維持した。 |
| [JDK-8235173](https://bugs.openjdk.org/browse/JDK-8235173) | Nimbus から Motif に切り替えると JTable の一部のセルに切り替え前の文字アンチエイリアス設定が残る。 | Synth で一時的に置き換えた標準レンダラを戻す際に UI を更新し、新しい描画設定を反映させる。 |
| [JDK-6434613](https://bugs.openjdk.org/browse/JDK-6434613) | Metal で最小化した内部フレームのボタン間を Tab 移動しても古い選択が残り Ctrl+F5 で別のフレームを復元する。 | ボタンのフォーカス取得時に対応する内部フレームを選択し、取っ手の背景に選択状態を反映する。 |
| [JDK-6532380](https://bugs.openjdk.org/browse/JDK-6532380) | 表の列幅変更中にマウスが見出しから行へ移動すると矢印カーソルに戻る。 | 列幅変更中は表本体にもリサイズカーソルを指定し、ボタン解放時または UI 交換時に元に戻す。 |
| [JDK-4478121](https://bugs.openjdk.org/browse/JDK-4478121) | 表の標準セル編集欄で g、j などの下に伸びる部分が枠に隠れる。 | 文字の高さと上下の枠を収容できない行では、左右の枠を残し文字の縦方向の描画領域を確保する。 |
| [JDK-8348041](https://bugs.openjdk.org/browse/JDK-8348041) | Linux でサブメニューを選択後に再び右クリックすると、開いたメニューが直ちに閉じる。 | 新しいサブメニュー内に届いた未消費の右ボタン解放では選択経路を解除しない。 |
| [JDK-8075084](https://bugs.openjdk.org/browse/JDK-8075084) | スクロールバーの矢印ボタンの調整通知中にモーダル画面を表示すると、マウスを離した後も反復スクロールが続く。 | 通知中のボタン解放と所有ウィンドウのフォーカス喪失を検出し、押下状態と反復開始を取り消す。 |
| [JDK-5097047](https://bugs.openjdk.org/browse/JDK-5097047) | JEditorPane の双方向レイアウトを1.5倍に拡大すると画面用の丸め誤差も拡大し、Tahoma の Shellbook で隣接した文字が接触する。 | 描画先の変換が計測時と異なる場合はその描画先に合わせて文字を再配置し、画面座標用のレイアウトは保持する。 |
| [JDK-6501651](https://bugs.openjdk.org/browse/JDK-6501651) | 双方向テキストの印刷時に画面用の文字幅が使われ、印刷先の字幅と行の折返しが一致しない。 | TextLayoutStrategy はレイアウト時にフォント描画コンテキストが変わっていれば改行と文字の計測をやり直す。 |
| [JDK-8013765](https://bugs.openjdk.org/browse/JDK-8013765) | 画像付き HTML のアンカーへ移動した後に画像の寸法が確定すると、指定位置が画面上端からずれる。 | 閲覧中のアンカーが上端に揃っている場合は画像の再配置後に位置を合わせ直し、利用者がスクロールした場合は移動させない。 |
| [JDK-8172336](https://bugs.openjdk.org/browse/JDK-8172336) | JEditorPane.setText で長い段落を読み込むと、国際化表示で4096文字の追加ごとに段落全体を再計測し、文字数のほぼ二乗の時間がかかる。空白の有無による差は再現せず。 | 標準の PlainEditorKit と PlainDocument でフィルターも CR もない場合は一括挿入し、従来と同じ改行属性を設定する。 |
| [JDK-5070399](https://bugs.openjdk.org/browse/JDK-5070399) | 非表示の親ウィンドウに JOptionPane の内部入力ダイアログを開くと、表示後も選択されない。 | 内部ダイアログの表示と選択に先立って非表示の親を表示する。 |
| [JDK-6474775](https://bugs.openjdk.org/browse/JDK-6474775) | 内部フレーム間でポインターをタイトルバーから別のタイトルバーへ直接移動すると、フレームに登録した mouseEntered が呼ばれず選択が追従しない。 | タイトルバーの進入・退出イベントの座標をフレーム基準に変換し、内部フレームに転送する。 |
| [JDK-5107627](https://bugs.openjdk.org/browse/JDK-5107627) | JTable の下端で一部しか見えていない行のコンボボックスを開くと、自動スクロール後の編集欄と候補一覧の間に隙間ができる。 | 自動スクロールする表の一部だけ見えるコンボボックスでは選択時のスクロール後に押下イベントをエディターに転送する。 |
| [JDK-6477798](https://bugs.openjdk.org/browse/JDK-6477798) | Metal のツールバーを親の高さまで広げて下端からドラッグすると、移動先を示す枠がマウスから離れる。 | ドラッグ開始位置をツールバーの実寸から表示枠の推奨寸法へ縦横の向きに応じて比例換算する。 |
| [JDK-4192122](https://bugs.openjdk.org/browse/JDK-4192122) | Metal のボタンに余白のない EmptyBorder を指定して推奨サイズで表示するとフォーカス枠の下辺などが欠ける。 | フォーカス枠の端が部品の外に出る場合、描画可能な最外周までに収める。 |
| [JDK-6529277](https://bugs.openjdk.org/browse/JDK-6529277) | Metal のチェックボックスで余白をなくすと、フォーカス枠の上下と左側が欠け、ラベルの右側に青い縦線だけが残る。 | 部品内に収まるようフォーカス枠の各辺の座標を調整する。 |
| [JDK-6660840](https://bugs.openjdk.org/browse/JDK-6660840) | Nimbus の右から左に表示する内部フレームでタイトルバーのアイコンを押すと、システムメニューが右にずれてフレームの外に出る。 | 右から左の表示ではアイコンの右端をフレーム座標に変換し、そこからメニューの推奨幅を引いた位置に開く。 |
| [JDK-7158975](https://bugs.openjdk.org/browse/JDK-7158975) | 右から左の文字列を置き換えた際、挿入通知の中からウィンドウの pack を呼ぶと古い文字列の末尾で行の配置が止まる。 | 段落の現在の長さと計測対象が異なる場合は行の配置に先立ち改行位置の計測器を作り直す。 |
| [JDK-4403550](https://bugs.openjdk.org/browse/JDK-4403550) | 非表示だったテキスト欄を表示しても寸法がゼロのままで表示されない。 | 独立して検証される部品の表示変更時は親にも再レイアウトを要求する。 |
| [JDK-5107371](https://bugs.openjdk.org/browse/JDK-5107371) | 選択中の内部フレームで外観切替後に Ctrl+Space が効かない。 | UI 取付時に選択済みならアクティブ化時と同様にキー操作を登録して有効化する。 |
| [JDK-6204363](https://bugs.openjdk.org/browse/JDK-6204363) | Metal 装飾のウィンドウで FlowLayout の全要素が横一列に入る幅より小さくできない。 | 明示的な最小サイズ指定がなければ最も幅の広い子と余白を基に最小幅を算出し、折り返しを許す。 |
| [JDK-6566185](https://bugs.openjdk.org/browse/JDK-6566185) | メニューのポップアップを別の部品から開いた後、元のメニューから開けなくなる。 | メニューの選択時に閉じたポップアップの呼び出し元を元のメニューへ戻す。 |
| [JDK-8044493](https://bugs.openjdk.org/browse/JDK-8044493) | 編集可能なコンボボックスをクリックしても別の部品のポップアップが開いたままになる。 | コンボボックス自身のポップアップを操作する場合だけ自動解除の対象から除外する。 |
| [JDK-6649664](https://bugs.openjdk.org/browse/JDK-6649664) | ファイル選択画面で長いフォルダー名を編集すると末尾のカーソルが表示領域外に出る。 | 名前の編集欄の幅をリストの表示範囲に収め、入力欄内で横スクロールさせる。 |
| [JDK-5067820](https://bugs.openjdk.org/browse/JDK-5067820) | ファイル選択ダイアログを繰り返し開くと同じファイルの再指定が一覧に反映されない。 | 再表示時に選択ファイルが指定済みで一覧の選択が空なら選択を再同期する。 |
| [JDK-8024023](https://bugs.openjdk.org/browse/JDK-8024023) | ファイル選択ダイアログで事前指定したファイルが未選択で表示される。Metal でも確認。 | ディレクトリへの非同期追加時に指定ファイルの選択を反映し、初期フォーカス取得で消さない。 |
| [JDK-6555740](https://bugs.openjdk.org/browse/JDK-6555740) | Metal のファイル一覧でファイル名欄へ Tab 移動して戻ると選択が消える。 | フォーカスの移動だけでは選択を解除せず、ファイル名を編集したときに解除する。 |
| [JDK-4346879](https://bugs.openjdk.org/browse/JDK-4346879) | 内部フレームを非表示にしても開いていたメニューが残る。 | そのフレーム内から開いたメニューの選択経路を非表示時に解除する。 |
| [JDK-6465945](https://bugs.openjdk.org/browse/JDK-6465945) | 入れ子の内部フレームで外側が非アクティブになっても内側が選択されたままになる。 | 親フレームの選択解除時に子の選択を一時解除し、再選択時に同じデスクトップ上の子を復帰させる。 |
| [JDK-5078557](https://bugs.openjdk.org/browse/JDK-5078557) | 表のコンボボックス編集でポップアップ表示直前に候補を再読込すると編集が確定し、表示位置を取得できず例外になる。 | 表示準備の通知中に生じた選択変更でセル編集を終了しないようにする。 |
| [JDK-6290973](https://bugs.openjdk.org/browse/JDK-6290973) | 表で行の一部が見える高さのとき Page Down と Page Up の移動行数が一致しない。 | 上方向は選択行の最終画素から移動先を求め、下方向と同じ端数処理にする。 |
| [JDK-6458460](https://bugs.openjdk.org/browse/JDK-6458460) | 表の列を左へドラッグすると元の位置の右罫線が消える。 | 縦罫線を表示する場合は元の列を塗りつぶす範囲から境界線を除外する。 |
| [JDK-6584893](https://bugs.openjdk.org/browse/JDK-6584893) | 自動列幅調整を無効にした表で最終列を右の余白へドラッグすると見出しだけが移動し、セルが欠ける。 | 列幅を維持したままドラッグ中だけ表の描画幅をビューポートまで広げ、終了時に元に戻す。 |
| [JDK-6506086](https://bugs.openjdk.org/browse/JDK-6506086) | 不正な子要素を含む select の解析で option の暗黙の挿入と終了が際限なく繰り返されスタックがあふれる。 | DTD の一回以上の繰り返し条件は一回消費した後に同じ子要素を必須として返さない。 |
| [JDK-6819711](https://bugs.openjdk.org/browse/JDK-6819711) | 双方向テキストの改行時に GlyphView.breakView が作った断片から GlyphPainter2 が失われる。 | 行の組み立て後に行末断片の描画担当が未設定の場合は断片の文字範囲で TextLayout を再生成する。 |
| [JDK-6540252](https://bugs.openjdk.org/browse/JDK-6540252) | OS に未登録の Font.createFont 由来のフォントを JLabel に指定すると HTML 表示だけ別のフォントになる。 | BasicHTML でスタイルシートの既定スタイルにフォント本体を保持し、同じファミリーの文字はそこから派生させる。 |
| [JDK-8019279](https://bugs.openjdk.org/browse/JDK-8019279) | HTML ラベルを横に広げた直後、再描画前に取得する推奨の高さが以前の折り返し幅のままになる。報告例の HTML 前の空白を除いて確認。 | 推奨寸法を測るときに現在のラベルの幅で HTML を再配置し、元の推奨幅を維持する。 |
| [JDK-6817939](https://bugs.openjdk.org/browse/JDK-6817939) | コンボボックスの選択通知で確認ダイアログを開くと候補一覧が残る。 | マウスで選んだ項目を保持し、一覧を閉じてから選択を確定してアクションを通知する。 |
| [JDK-8309460](https://bugs.openjdk.org/browse/JDK-8309460) | 分数倍率でスクロールバーのつまみを移動すると、部分再描画の境界に以前のつまみの線が残る。 | Basic と Metal の更新範囲を移動前後のつまみの外側へ上下左右に1論理ピクセル広げ、倍率による境界の丸め差を吸収する。 |
| [JDK-6506725](https://bugs.openjdk.org/browse/JDK-6506725) | 最小化した内部フレームのアイコンを上側へ移動してからデスクトップを縮めると、アイコンの Y 座標が負になり表示領域から消える。 | 親の高さの変化に合わせてアイコンを移動するとき、下端からの距離を可能な限り保ちながら上下の表示範囲に収める。 |
| [JDK-6624114](https://bugs.openjdk.org/browse/JDK-6624114) | Nimbus から Motif に切り替えた後、最小化した内部フレームのメニュー寸法を求めると古い Synth メニューで NullPointerException が起きる。 | デスクトップアイコン用のタイトルバーを取り外す際に既定設定も解除し、不要になった Synth メニューをアイコンから切り離す。 |
| [JDK-6594096](https://bugs.openjdk.org/browse/JDK-6594096) | Nimbus の内部フレームを非選択のまま表示した直後だけ四隅の丸みに灰色の画素が残る。 | 共通 UI 初期化後も Synth の不透明度設定を反映し、選択を切り替えた後と同じ背景を描く。 |
| [JDK-6723524](https://bugs.openjdk.org/browse/JDK-6723524) | Nimbus の JTable に不透明な JCheckBox を使ったセルレンダラを設定すると、未選択行の背景色がチェックボックスの背景色に置き換わる。 | 表のチェックボックスを描く際は、チェックの有無から背景色を選ばずセルに設定された背景色を使う。 |
| [JDK-6714320](https://bugs.openjdk.org/browse/JDK-6714320) | Nimbus の TabbedPane.font で文字を大きくすると、通常タブと選択タブのフォントが異なりラベルがタブの幅に収まらない。 | タブ専用のフォント指定がない場合は各状態で TabbedPane.font を使い、寸法計算と描画を揃える。 |
| [JDK-6772691](https://bugs.openjdk.org/browse/JDK-6772691) | Nimbus で JTabbedPane の sizeVariant を mini にすると、未選択タブの文字だけ通常サイズに戻りマウス通過時に縮む。 | 通常状態のタブにも選択・マウス通過時と同じサイズ指定を適用し、明示的に設定したフォントを優先する。 |
| [JDK-4629935](https://bugs.openjdk.org/browse/JDK-4629935) | JTextField のアラビア語と数字の境界でスペースの位置が乱れ、同方向の矢印キーでキャレット位置が循環する。 | 方向が異なる区間の境界で末尾空白が段落の方向に戻る場合はその区間の方向で再配置する。 |
| [JDK-4280944](https://bugs.openjdk.org/browse/JDK-4280944) | JTextPane で末尾まで小さいフォントを適用しても暗黙の改行だけ既定フォントが残り、最終行の高さが増える。 | ほかの文字がある行では文書末尾の暗黙の改行だけを含むビューが行の高さを広げないようにする。 |
| [JDK-6569904](https://bugs.openjdk.org/browse/JDK-6569904) | 字下げ付き段落の優先幅が不足し、優先サイズで配置しても不要な折り返しが生じてキャレットが高くなる。 | ParagraphView の優先幅に先頭行の正の字下げ幅を含める。 |
| [JDK-6289690](https://bugs.openjdk.org/browse/JDK-6289690) | RTL のコンボに長短の選択肢が混在すると短い項目まで表示枠外に出る。 | 水平スクロールのないポップアップに合わせ、RTL のリスト幅を表示領域に揃えた。 |
| [JDK-6415003](https://bugs.openjdk.org/browse/JDK-6415003) | 右から左に指定した段落で括弧が反転せず「}Customer[」になる。 | 文書全体よりも段落の書字方向を優先し「{Customer]」と表示する。 |
| [JDK-6435886](https://bugs.openjdk.org/browse/JDK-6435886) | 左から右に配置するラベルやボタンで、アラビア語に英単語が続くと表示順が逆になる。 | 双方向テキストの基底方向をラベルとボタンの向きに揃えた。 |
| [JDK-8040663](https://bugs.openjdk.org/browse/JDK-8040663) | RTL に設定したラベルとボタンが、英字から始まるアラビア語混在文字列をテキスト欄と異なる順番で表示する。 | 文字列の先頭文字に依存せず部品の向きで計測・描画する。 |
| [JDK-4821584](https://bugs.openjdk.org/browse/JDK-4821584) | UIManager の既定値のキー集合が追加・削除を反映せず、コピー時にリソースの文字列も欠落する。 | 各層から優先順位順に値を統合し、辞書のコピーに翻訳済み文字列を含めた。アプリケーション設定の追加・重複・削除と遅延値の未評価を確認した。 |
| [JDK-5011207](https://bugs.openjdk.org/browse/JDK-5011207) | ファイル選択画面で大小文字だけの変更を同名ファイルとの衝突として扱う。 | 元ファイルと等価で綴りの大小だけが異なり正規パスが一致する場合に限り変更を許す。異なる正規パスでは拒否することも確認した。 |
| [JDK-5011212](https://bugs.openjdk.org/browse/JDK-5011212) | 大文字小文字の違いを無視するファイルシステムで再読込後に古い表示名が残る。 | パスの等価性に加えて表示名を比較し、綴りだけが変わった場合も一覧に反映する。大小文字を区別しない模擬ディレクトリで確認した。 |
| [JDK-4222732](https://bugs.openjdk.org/browse/JDK-4222732) | JTable にタイトル付きの枠を指定すると先頭行とタイトルが重なり、タイトル上のクリックも行選択として扱う。 | 枠の余白をセル位置とヒット判定、列幅の割り当て、推奨寸法、罫線と見出しの描画に反映する。 |
| [JDK-6468247](https://bugs.openjdk.org/browse/JDK-6468247) | JPopupMenu に埋め込んだ入力欄で Ctrl+Tab を押すとメニューを開いたまま外部の部品へ移動する。 | ポップアップをフォーカス移動のルートにして子部品間の移動を内部に留める。 |
| [JDK-8065535](https://bugs.openjdk.org/browse/JDK-8065535) | JInternalFrame から開いた JPopupMenu 内の JTextArea にフォーカスがあると Escape で閉じられない。 | 呼び出し元のルートペインの外でも Escape が届くようにポップアップ内の子部品向けに取消操作を登録する。 |
| [JDK-6787890](https://bugs.openjdk.org/browse/JDK-6787890) | 右から左に入力したアラビア語の末尾に空白を追加して単語が次の行に移ると、前の行でキャレットの進行方向が反転する。 | 折り返しで再分割された行末の断片に対応する TextLayout を作り直し、双方向テキスト用の描画と位置判定を維持する。 |
| [JDK-6726342](https://bugs.openjdk.org/browse/JDK-6726342) | JSplitPane の仕切りを動かすと JTable が自動的に列幅を調整してセル編集を終了し、入力欄のキャレットが消える。 | 自動レイアウト中の列幅変更では編集中の部品を維持し、新しいセル範囲に合わせて位置と大きさを更新する。 |
| [JDK-6423444](https://bugs.openjdk.org/browse/JDK-6423444) | JTable で入力時にエディターへフォーカスを渡す設定にすると、Ctrl+Tab で指定した次の部品に移れず、Ctrl を離すとエディターに戻る。 | エディターから表への前進移動は明示された次の部品へ引き継ぎ、キーを離したときにエディターがフォーカスを取り戻さないようにする。 |
| [JDK-6225300](https://bugs.openjdk.org/browse/JDK-6225300) | JTable のセルエディターに複数の入力欄があると、Tab で次の入力欄へ移る前に編集が終了する。 | Tab と Shift+Tab ではフォーカス移動先が同じエディター内なら編集を続け、端から出る場合に通常のセル移動を行う。 |
| [JDK-8265189](https://bugs.openjdk.org/browse/JDK-8265189) | JComboBox で表示前に選択を2度変更すると、初めて開いた候補一覧の表示範囲から選択中の項目が外れる。 | BasicComboPopup が実際の表示寸法で開いた直後に選択行を表示範囲に収める。 |
| [JDK-6442817](https://bugs.openjdk.org/browse/JDK-6442817) | HTML 表のセルに大きいフォントで追加入力すると末尾の文字の一部が描画されない。 | セル入力で表の幅が伸びる場合も新たな文字の範囲を含むよう、表の再描画範囲を水平方向に広げる。 |
| [JDK-6532370](https://bugs.openjdk.org/browse/JDK-6532370) | HTML 表の右端のセルに入力して表が広がると古い幅の外側の罫線が表示されない。 | 表の変更時に変更前の幅で描画を打ち切らず、表が占める高さの範囲をコンポーネントの左右端まで再描画する。 |
| [JDK-6359526](https://bugs.openjdk.org/browse/JDK-6359526) | HTML の空の background 属性が相対 URL として解釈され、ページ自体を背景画像として読み込む。 | 空文字または空白だけの background 属性を CSS の背景画像に変換しない。 |
| [JDK-5037834](https://bugs.openjdk.org/browse/JDK-5037834) | ラジオボタンの長い HTML ラベルを変更すると、最初の描画と次の描画でテキストの縦位置がずれる。 | 表示可能幅が HTML の推奨幅を下回る場合は折り返し後の高さを計測してから縦位置を決める。 |
| [JDK-5064930](https://bugs.openjdk.org/browse/JDK-5064930) | HTML の段落と水平線やリストの間の改行を削除した後、カーソルが次のブロックの先頭に残り、前の行の末尾を指せなくなる。 | 改行が消えて隣接ブロックが同じ位置を共有するとき、挿入位置を前の段落の末尾に対応させる。 |
| [JDK-4697750](https://bugs.openjdk.org/browse/JDK-4697750) | HTML 表の直後で Backspace を押すとカーソルが表の外に残り、続けて押すとセル内の文字が削除される。 | 選択範囲のない Backspace でセルの境界に達したら末尾改行を残してカーソルをセル内に移す。 |
| [JDK-4521993](https://bugs.openjdk.org/browse/JDK-4521993) | 空の HTML 表セルに書式付きのテキストを貼り付けると表の外に挿入される。 | HTML の途中挿入ではカーソルを含む最も内側のセルを挿入先にし、セル先頭では直前の要素との共通の親から挿入先に降りる。 |
| [JDK-4675772](https://bugs.openjdk.org/browse/JDK-4675772) | UIDefaults が別のクラスローダーで取得した同名の UI クラスを返す。 | 指定されたローダーでクラスを解決し、別ローダーの UI ファクトリを再利用しない。 |
| [JDK-4848179](https://bugs.openjdk.org/browse/JDK-4848179) | 空の枝に最初の子要素を挿入してもビューが生成されない。 | 子が 0 件でも構造変更を伴う挿入を処理する。 |
| [JDK-8319880](https://bugs.openjdk.org/browse/JDK-8319880) | マウス解放の通知が届かず、フォーカスを失った後も自動スクロールが続く。 | フォーカス喪失時に当該コンポーネントの自動スクロールを停止する。 |
| [JDK-6927431](https://bugs.openjdk.org/browse/JDK-6927431) | タイ文字などで削除時に結合記号だけが残る。 | 結合記号に隣接する Backspace と Delete は文字境界まで削除する。 |
| [JDK-6689945](https://bugs.openjdk.org/browse/JDK-6689945) | テキスト欄でスクロール可能範囲が 1 ピクセルずれる。 | FieldView と BasicTextFieldUI でキャレット用の余白が二重に引かれないようにした。 |
| [JDK-8239907](https://bugs.openjdk.org/browse/JDK-8239907) | 編集不可の HTML の右端に背景色が塗られない。 | 編集用の余白を読み取り専用の本文から除外した。 |
| [JDK-6355566](https://bugs.openjdk.org/browse/JDK-6355566) | CJK 拡張 A の文字が直前の英単語の一部として選択される。 | 単語境界の計測時に拡張 A を表意文字として扱う。 |
| [JDK-6307514](https://bugs.openjdk.org/browse/JDK-6307514) | 補助漢字を含むテキスト欄が BorderLayout で文字より低くなる。 | 高さ未確定でも複雑な文字列のビューをレイアウトして高さを求める。 |
| [JDK-8298149](https://bugs.openjdk.org/browse/JDK-8298149) | Nimbus の無効なラジオボタンやチェックボックスに指定した文字色が既定色に戻ることがある。 | 同じキーを含む複数の既定値を集約した後にアプリケーションからの指定を優先する。 |
| [JDK-6260936](https://bugs.openjdk.org/browse/JDK-6260936) | Synth の JTable で Boolean 値が true のセルだけ背景色がチェックボックスの色に変わる。 | 既定の真偽値レンダラーの背景をセルの値と独立した表の選択状態に合わせて描画する。 |
| [JDK-6776500](https://bugs.openjdk.org/browse/JDK-6776500) | Synth の XML で idref により参照した色が名前に一致するスタイルで上書きされない。 | 参照色も直接指定した色と同様に UIResource として適用し利用者が設定した色と区別する。 |
| [JDK-6331724](https://bugs.openjdk.org/browse/JDK-6331724) | 閉じタグを省いた p 要素と名前付きアンカーの後に見出しを書くと見出しが段落末尾の右側に表示される。 | 見出し要素で段落を暗黙に閉じる前に未終了のアンカーを閉じ、見出しを独立したブロックとして扱う。 |
| [JDK-7065220](https://bugs.openjdk.org/browse/JDK-7065220) | 既定ロケールがトルコ語のとき HTML の実体参照 &IACUTE; の補完が失敗し、DTD 名 INDEX の小文字化もロケールに依存する。 | 実体名の完全一致を優先した上で代替検索と DTD 名の小文字化に Locale.ROOT を使う。 |
| [JDK-6259078](https://bugs.openjdk.org/browse/JDK-6259078) | Synth の JTable で既定のセルの文字色が表の前景色ではなく汎用ラベルの色になる。 | 表の色を使う設定の既定レンダラーでは表から取得した UIResource の文字色を保持する。 |
| [JDK-6778814](https://bugs.openjdk.org/browse/JDK-6778814) | Synth のスクロール式タブで描画処理にタブ領域の高さとしてペイン全体の高さが渡る。 | スクロールするパネルを原点にタブ配置と行数に応じて描画領域の厚さを計算する。 |
| [JDK-8281581](https://bugs.openjdk.org/browse/JDK-8281581) | Nimbus で JCheckBox に独自アイコンを指定するとキーボードフォーカスが見えない。 | 標準アイコンのフォーカス表示を使えない場合に Nimbus のフォーカス色で枠を描く。 |
| [JDK-6741939](https://bugs.openjdk.org/browse/JDK-6741939) | Nimbus のフロート可能なツールバーで独自レイアウトを指定すると先頭のボタンがハンドルと重なる。 | 標準配置以外でも向きに応じてハンドルの幅または高さを境界の余白に含める。 |
| [JDK-6739759](https://bugs.openjdk.org/browse/JDK-6739759) | Metal から Nimbus へ切り替えたツールバーと Nimbus で作成したツールバーでボタンの余白が異なる。 | ツールバーへの追加と取り外し時に Synth のボタン用スタイルを更新する。 |
| [JDK-4164177](https://bugs.openjdk.org/browse/JDK-4164177) | Swing 部品の前景色と背景色を変更しても支援技術に表示データ変更が通知されない。 | 作成済みの AccessibleContext に実際の色の変更を通知する。 |
| [JDK-6681947](https://bugs.openjdk.org/browse/JDK-6681947) | 同じ幅の JTabbedPane でもページ内の JTextField の列数によってタブ領域の優先高さが異なる。 | 配置済みのタブ領域の行数計算にページの優先幅ではなく実幅を使用する。 |
| [JDK-6817004](https://bugs.openjdk.org/browse/JDK-6817004) | JTabbedPane のタブが一列に収まっても追加するたびに優先高さが増える。 | 配置後は親から割り当てられた幅からタブの折り返し数を求める。 |
| [JDK-6727838](https://bugs.openjdk.org/browse/JDK-6727838) | Nimbus の JTable で JFormattedTextField をセル編集に使うと上下の余白で文字が欠ける。 | Synth の編集中の書式付き入力欄では行の高さとフォントに合わせて既定の上下余白を減らす。 |
| [JDK-6734172](https://bugs.openjdk.org/browse/JDK-6734172) | 独自エディタのある JComboBox を編集可能にしてから項目を追加すると高さが急変する。 | 編集可否や使用中のエディタが変わった時点で表示領域と最小サイズのキャッシュを破棄する。 |
| [JDK-6259279](https://bugs.openjdk.org/browse/JDK-6259279) | 前後に空白のある object を HTML として読み込むと後ろの空白がすべて消える。 | object の終了時に空白の連続を解除し、param の有無にかかわらず後続の空白を一つ保持する。 |
| [JDK-6296811](https://bugs.openjdk.org/browse/JDK-6296811) | Javadoc の表で td の bgcolor がクラスに指定した CSS の背景色を上書きし、白地に白文字になる。 | インライン CSS、スタイルシート、HTML の bgcolor の順に背景色を解決する。 |
| [JDK-5096555](https://bugs.openjdk.org/browse/JDK-5096555) | pre 内に br と p が混在すると段落の前後の文字が同じ行に重なり、一部が読めなくなる。 | pre 内の p の前で整形済みの行を閉じ、段落を行の兄弟要素として配置してから新しい行を開く。 |
| [JDK-6623965](https://bugs.openjdk.org/browse/JDK-6623965) | 明示的な p のない HTML 本文で Enter を押しても保存後に読み直すと挿入した改行が消える。 | ユーザーが分けた暗黙の段落の後続部分を p 要素として保存し、再読込時にも段落境界を保持する。 |
| [JDK-6721081](https://bugs.openjdk.org/browse/JDK-6721081) | br で終わる HTML を空の JEditorPane に順次貼り付けると最初の行間だけがほぼ倍になる。 | 最初の貼り付けに続いて br の直後に補う段落区切りを暗黙の改行とし、見かけの空行を増やさない。 |
| [JDK-8288825](https://bugs.openjdk.org/browse/JDK-8288825) | 折返しのある HTML 段落の後から Backspace で削除を続けると古い GlyphView が文書外を読み再描画で StateInvariantError になる。 | 削除時に末尾が変わり折返し行が段落外に残る場合は行の配置を無効化し、再描画前に再構築する。 |
| [JDK-5036141](https://bugs.openjdk.org/browse/JDK-5036141) | JTextArea でドラッグ中にマウス解放が届かずフォーカスを失うと、その後のキャレット移動が通知されない。 | フォーカス喪失時とドロップ位置の解除時にもドラッグ中の通知抑止を終了する。 |
| [JDK-6384834](https://bugs.openjdk.org/browse/JDK-6384834) | HTML のリンクをキーボードで選択した後、別の文書に切り替えても前のリンクの強調表示が残る。 | 文書変更時とキットの取り外し時にリンク移動の強調表示だけを解除し、次の移動先を新しい文書で管理する。 |
| [JDK-5007686](https://bugs.openjdk.org/browse/JDK-5007686) | 単独のプレーンテキストの JEditorPane でフォントサイズをゼロから戻しても、推奨幅が以前の狭い幅から変わらない。 | ビューポート外では現在のフォントで行幅を計測し、以前の割り当て幅に固定しない。 |
| [JDK-6223727](https://bugs.openjdk.org/browse/JDK-6223727) | 10列の折り返しありの JTextArea で初回の pack では先頭行しか収まらず、2回目に高さが変わる。 | 初回の高さ計算に列数による幅とキャレットの余白を反映する。 |
| [JDK-6491856](https://bugs.openjdk.org/browse/JDK-6491856) | 列数を指定せずに折り返しを有効にした JTextArea の初回推奨高さが、複数行の文でも1行分になる。 | 最初のレイアウト前に推奨幅で折り返した高さを計算する。 |
| [JDK-4817463](https://bugs.openjdk.org/browse/JDK-4817463) | DefaultStyledDocument で隣り合う文字に順次異なる JLabel を設定すると、2個目が文字のまま表示される。 | 既存の文字要素に部品属性が追加されたときも表示用のビューを作り直す。 |
| [JDK-4788058](https://bugs.openjdk.org/browse/JDK-4788058) | JTextPane でアイコン1個を選び同じ文書の末尾へ移動すると、空白だけになってアイコンが消える。 | 同一 JVM のプレーンテキスト形式の JTextPane 間ではアイコンも転送し、テキストとして受け取る場合は従来の空白を維持する。 |
| [JDK-8329849](https://bugs.openjdk.org/browse/JDK-8329849) | HTML で大きな文字を含む行を折り返すと次の段落と 15 ピクセル重なる。 | 再利用した行の高さが変わった場合にも段落全体の必要寸法を計算し直す。 |
| [JDK-6514135](https://bugs.openjdk.org/browse/JDK-6514135) | StyledDocument でカーソル位置を含む文字列全体を太字にしても同じ要素内で挿入した文字が太字にならない。 | 入力属性を参照する文字の書式変更を監視し、要素が置き換わらない場合も入力属性を更新する。 |
| [JDK-6578038](https://bugs.openjdk.org/browse/JDK-6578038) | 末尾まで太字の JTextPane を空の文書に切り替えると新しい入力も太字になる。 | 文書の切り替え時に以前の入力属性を消し、新しい文書の先頭から読み直す。 |
| [JDK-4760086](https://bugs.openjdk.org/browse/JDK-4760086) | 電話番号用の MaskFormatter を設定した欄で Home を押すと入力できない先頭の括弧に移動する。 | Home で最初の入力可能位置に移動する。全選択には先頭の固定文字も含める。 |
| [JDK-6194377](https://bugs.openjdk.org/browse/JDK-6194377) | アラビア文字とタブが混じる折り返しなしの JTextArea で推奨幅がタブなしと同じになり行末までスクロールできない。 | 推奨幅と最小幅の計算に描画時と同じタブ位置を使う。 |
| [JDK-6194375](https://bugs.openjdk.org/browse/JDK-6194375) | アラビア文字が混じる JTextArea で文字単位の折り返しを指定しても単語の境界で折り返す。 | 文字単位を指定した場合は双方向テキストの改行位置を文字境界で求める。 |
| [JDK-6348509](https://bugs.openjdk.org/browse/JDK-6348509) | ドイツ語の書式で JTable の Float が 1,5 と表示されても編集時は 1.5 になり、コンマ入力を確定できない。 | Float と Double の編集で書式ロケールの小数記号を使い、数値の精度と指数表記を保つ。 |
| [JDK-6333197](https://bugs.openjdk.org/browse/JDK-6333197) | 右から左に表示する JTable で既定のセル描画部品と入力欄が左から右の向きに残る。 | 表の向きを既定の部品へ反映し、数値は文字方向に従って末尾に揃える。 |
| [JDK-6236158](https://bugs.openjdk.org/browse/JDK-6236158) | DefaultTableModel.moveRow で編集中の位置に別の行が入ると、編集確定時に別の行のデータを上書きする。 | 編集開始時の行の参照と更新後の行を比較して置き換わったときだけ編集を取り消す。 |
| [JDK-6592461](https://bugs.openjdk.org/browse/JDK-6592461) | JTable の昇順ソートで先頭の AMZN を YHOO に更新すると、移動先のセルが再描画範囲から外れる。 | ソーターに更新を伝えた後に描画範囲を決め、表示順が変わった場合は移動先も更新する。 |
| [JDK-6625663](https://bugs.openjdk.org/browse/JDK-6625663) | JTable で更新時の再ソートを有効にし、値の変更で行が移動するとソート列以外に更新前の表示が残る。 | ソーターの変更通知を受けた場合は並べ替え後の表を全列再描画する。 |
| [JDK-4484778](https://bugs.openjdk.org/browse/JDK-4484778) | HTMLWriter で object を保存すると param が開始タグの属性に変わり、終了タグも消える。 | ObjectView 用の名前付き値に加えて param の属性と順序を保持し、object の子として書き出して終了タグを付ける。 |
| [JDK-4950344](https://bugs.openjdk.org/browse/JDK-4950344) | HTML の head に続く frameset の前に ParserDelegator が暗黙の body を追加し、後から明示した body も失われる。 | frameset を body に代わる構造として解析し、frame の通知と後続の明示的な body を維持する。 |
| [JDK-6524228](https://bugs.openjdk.org/browse/JDK-6524228) | ABC を事前設定した GapContent から DefaultStyledDocument を作ると文書長は 3 だがルート終端は 1 で先頭文字しか表示されない。 | 初期の本文要素と双方向テキスト要素の終端に暗黙の改行を含む Content の長さを用いる。 |
| [JDK-6596621](https://bugs.openjdk.org/browse/JDK-6596621) | リンクの href に含む &Nu= がギリシャ文字に変換され、クエリのパラメータ名が失われる。 | 属性内でセミコロンなしの名前の直後が等号なら参照を文字列のまま残し、終端付き参照は従来どおり変換する。 |
| [JDK-4674172](https://bugs.openjdk.org/browse/JDK-4674172) | 重ねたデスクトップアイコンの手前のフレームを開いて再度最小化すると、アイコンが背面に移る。 | 復元時に重なっていたアイコンの前後関係を弱参照で保持し、再度最小化したときに同じレイヤー内の順序を戻す。 |
| [JDK-4765334](https://bugs.openjdk.org/browse/JDK-4765334) | 内部フレームを復元中に別のアイコンを元の位置へ移すと、再度最小化したアイコンがその下に隠れる。 | 前回表示時には重なっていなかった別のアイコンが位置を占めていれば、空き位置を再計算する。 |
| [JDK-6550721](https://bugs.openjdk.org/browse/JDK-6550721) | 右から左の JEditorPane で pre 要素内の文字列が描画領域外に配置される。 | LineView の折返し判定だけを無制限にし、右揃えの行の配置には実際の幅を使う。 |
| [JDK-8180402](https://bugs.openjdk.org/browse/JDK-8180402) | table の CSS text-align を right にすると表全体が右に移動し、セル内の文字は左揃えのままになる。 | 表の位置は HTML の align または親の配置に従い、表に指定された text-align は行を通してセルに継承し、保存時も CSS として残す。 |
| [JDK-6518339](https://bugs.openjdk.org/browse/JDK-6518339) | HTML 表で行をまたぐセルの文字が後続行の bgcolor で塗りつぶされる。 | rowspan のある表ではセルの割り当て範囲に開始行の背景を描き、後続行から上書きしない。 |
| [JDK-6540255](https://bugs.openjdk.org/browse/JDK-6540255) | 右揃えで保存済みの HTML 段落を読み直し中央揃えに編集しても保存結果が右揃えに戻る。 | HTMLWriter が元の align より編集後の text-align を優先して出力する。 |
| [JDK-6436038](https://bugs.openjdk.org/browse/JDK-6436038) | HTMLEditorKit で p の align=right を読むと StyleConstants.getAlignment が左揃えを返し、再保存後は CSS 指定の段落も左揃えになる。 | 段落の align を読込時に CSS の text-align へ反映し、明示された CSS を優先する。 |
| [JDK-5099610](https://bugs.openjdk.org/browse/JDK-5099610) | 右から左に列を並べた VERTICAL_WRAP の JList で、表示範囲の左下が最終列の空白に重なると、ほかの列に見える項目があっても getLastVisibleIndex が -1 を返す。 | 最終列の下が空白なら表示領域の下辺を先頭側から列の並び順に走査し、最後に見えるセルを返す。 |
| [JDK-6355336](https://bugs.openjdk.org/browse/JDK-6355336) | MaskFormatter で上書きを無効にすると、空欄でも全桁入力済みでも文字を挿入できない。 | 挿入モードでは区切り文字を固定したまま入力可能な桁を移動し、末尾からあふれる分を取り除く。 |
| [JDK-6741934](https://bugs.openjdk.org/browse/JDK-6741934) | マスク付きの入力欄で1文字入力してフォーカスを移し、取り消しを繰り返すとマスクが消え、次の入力で StringIndexOutOfBoundsException になる。 | 表示内容が同じときの再設定を省き、DefaultFormatter による置換の削除と挿入を1回の取り消しで元に戻せるようにする。 |
| [JDK-4673852](https://bugs.openjdk.org/browse/JDK-4673852) | HTML 編集で BR を挿入するとキャレットが前の行末に残る。 | 挿入位置の直前が BR 要素の場合も改行と同じく次の行頭にキャレットを配置する。 |
| [JDK-6780500](https://bugs.openjdk.org/browse/JDK-6780500) | Nimbus のツールバーで文字だけのボタンが無効でも有効時と同じ外見になる。 | 無効時にはツールバー内でも非活性の文字色を適用する。 |
| [JDK-6719550](https://bugs.openjdk.org/browse/JDK-6719550) | Nimbus で HTML を含む小さなボタンのベースライン取得時に例外が発生する。 | 文字の配置領域が空ならベースラインなしを返す。通常寸法では位置を取得できる。 |
| [JDK-4422795](https://bugs.openjdk.org/browse/JDK-4422795) | Metal の表見出しの枠が外観切り替え後も残る。 | 既定の枠を UIResource として交換可能にした。右側の余白は既に 2 ピクセルあり維持した。 |
| [JDK-6459120](https://bugs.openjdk.org/browse/JDK-6459120) | フレーム内容と既定レイヤーで部品が重なっても JLayeredPane が重なりなしと判定する。 | 複数の子がある場合は重なりを考慮した再描画を行う。 |
| [JDK-6511135](https://bugs.openjdk.org/browse/JDK-6511135) | 直列化できないエディターを含む JComboBox を保存すると、その後の描画に失敗する。 | 保存に失敗した場合も UI の再設定を行い、子部品と描画機能を維持する。 |
| [JDK-4474804](https://bugs.openjdk.org/browse/JDK-4474804) | 右ボタンでも内部フレームのリサイズが始まる。 | 左ボタンだけでサイズ変更を開始・終了する。Xvfb で左右のボタンを比較。 |
| [JDK-6542832](https://bugs.openjdk.org/browse/JDK-6542832) | JInternalFrame のサイズ変更後、親のガラスペインが非表示になりカーソルも失われる。 | 変更開始時の表示状態とカーソルを保存して終了時に復元する。 |
| [JDK-5099568](https://bugs.openjdk.org/browse/JDK-5099568) | 無効な JSpinner の入力欄をクリックするとキャレットが移動する。 | 無効なテキスト部品では DefaultCaret がマウス押下、解放、ドラッグ、クリックを無視する。再有効化後は移動する。 |
| [JDK-8398684](https://bugs.openjdk.org/browse/JDK-8398684) | SwingUtilities で通常の InputMap や ActionMap を UI 用に設定すると後から null を渡しても外れない。 | UI が設定した親への接続を記録し、アプリケーション側の親を残して UI マップだけを取得・解除する。 |
| [JDK-6921677](https://bugs.openjdk.org/browse/JDK-6921677) | ファイル選択ダイアログの種類を表示名の先頭文字で選択できない。 | Metal と Nimbus のフィルター一覧では説明文で照合し、同じ頭文字の候補を順に選択する。 |
| [JDK-6751900](https://bugs.openjdk.org/browse/JDK-6751900) | Nimbus のツールバーに直接 BasicToolBarUI を設定すると配置管理がなくなりボタンが見えない。 | UI 交換でレイアウトが取り除かれた場合も既定の配置に戻す。 |
| [JDK-8364394](https://bugs.openjdk.org/browse/JDK-8364394) | Metal の保存ダイアログでディレクトリ限定からファイル選択に切り替えると入力した名前が消える。 | 自動表示されたディレクトリのパスは消し、入力した保存名はファイル選択を許す両モードで維持する。 |
| [JDK-6525624](https://bugs.openjdk.org/browse/JDK-6525624) | JTextPane がフォントファミリーに個別の書体名を設定する。 | 既定の文書スタイルに Font.getFamily() の値を設定する。 |
| [JDK-4930166](https://bugs.openjdk.org/browse/JDK-4930166) | JInternalFrame のリサイズ可否を変更しても枠が再描画されない。 | 設定値が変わったときに再描画を要求する。 |
| [JDK-6487103](https://bugs.openjdk.org/browse/JDK-6487103) | Metal の左右のタブで背の高いアイコンを使うと折り返した列が逆方向に重なる。 | 列の重なりをタブ幅の半分までに制限する。 |
| [JDK-4861977](https://bugs.openjdk.org/browse/JDK-4861977) | スクロールしたデスクトップの内部ダイアログが画面外に配置される。 | デスクトップの表示領域を基準に中央へ配置し、子部品が親の場合も表示領域に収める。 |
| [JDK-4937160](https://bugs.openjdk.org/browse/JDK-4937160) | Motif で内部フレームのシステムメニューを右ダブルクリックすると閉じる。 | 閉じる操作は左ボタンのダブルクリックだけで実行する。 |
| [JDK-6466044](https://bugs.openjdk.org/browse/JDK-6466044) | HTML フレームの marginwidth または marginheight に指定した 0 が無視される。 | 0 の余白を反映し、片方だけの指定でも既存の下端と右端の余白を取り違えない。 |
| [JDK-4876245](https://bugs.openjdk.org/browse/JDK-4876245) | HTML 表でセルに CSS の vertical-align を指定しても中央に配置される。 | セルのスタイルを参照し、top と bottom を HTML の valign と同じ位置に描く。 |
| [JDK-6206391](https://bugs.openjdk.org/browse/JDK-6206391) | 閉じた JInternalFrame を再び dispose すると閉じた通知が重複する。 | 直接の破棄と setClosed、既定の終了操作のいずれでも閉じるたびに一度だけ通知する。 |
| [JDK-6962696](https://bugs.openjdk.org/browse/JDK-6962696) | Nimbus の長いスクロールバーで表示範囲が全体に一致してもつまみが残る。 | 最大寸法による制限とは独立にスクロールの要否を判定し、横と縦の両方で表示を更新する。 |
| [JDK-6534844](https://bugs.openjdk.org/browse/JDK-6534844) | Nimbus から Metal へ切り替えたツールバーを縦にしてもボタンが横並びのままになる。 | 既定レイアウトの再設定時にも向きの変更を通知するリスナーを登録する。 |
| [JDK-4988885](https://bugs.openjdk.org/browse/JDK-4988885) | HTML の改行を含む選択範囲をプレーンテキストとして貼り付けると改行が空白になる。 | コピー時に BR 要素の位置だけを改行に置き換える。連続する改行も保持する。 |
| [JDK-4406598](https://bugs.openjdk.org/browse/JDK-4406598) | JTextPane の文字スタイルが親から受け継いだ背景色を LabelView が無視する。 | LabelView と GlyphView が親スタイルも含めた背景属性を参照する。 |
| [JDK-8391317](https://bugs.openjdk.org/browse/JDK-8391317) | JSplitPane で UNKNOWN から左書きを明示しただけで部品を取り外して再追加する。25 では報告の左右反転とは異なり、その後の方向転換で部品を参照できなくなる。 | 水平方向の分割で書字方向が実際に変わった場合だけ、両方を外してから入れ替える。片側だけの配置と往復も確認。 |
| [JDK-6874158](https://bugs.openjdk.org/browse/JDK-6874158) | JTabbedPane のベースラインを取得した後に高いアイコンを追加しても位置が変わらない。 | アイコン変更時にベースラインのキャッシュを無効化し、初めから同じアイコンがある場合と一致させる。 |
| [JDK-8327785](https://bugs.openjdk.org/browse/JDK-8327785) | JLayer に枠付きの非不透明なビューを置くと枠が二度描かれる。 | 枠の描画はビューに任せ、レイヤー自身による重複描画を防ぐ。 |
| [JDK-6560948](https://bugs.openjdk.org/browse/JDK-6560948) | 負の先頭行インデントを設定した長い段落で半透明の文字の不透明度が 100 から 161 になる。 | 通常の描画で先頭行を描いた場合は重ね描きしない。部分再描画と全体描画で同じ濃さになる。 |
| [JDK-6415721](https://bugs.openjdk.org/browse/JDK-6415721) | 段落の先頭行を左へ張り出させると、本文領域の左側だけを再描画した際に短い文字列が消える。 | 通常の描画領域より左にクリップされた場合は先頭行の張り出しも描く。 |
| [JDK-6572822](https://bugs.openjdk.org/browse/JDK-6572822) | RowSorter があると行の追加・削除後に範囲選択の起点が変わる。 | 挿入・削除による行番号の移動を両端に適用。選択範囲と起点・終点を検査。 |
| [JDK-8165128](https://bugs.openjdk.org/browse/JDK-8165128) | 行ソート中のデータ更新で複数選択の起点が末尾に移動する。 | 選択のアンカーとリードを別々にモデル行へ変換して復元。更新時のソートとフィルタによる行番号変更を検証。 |
| [JDK-6521138](https://bugs.openjdk.org/browse/JDK-6521138) | スクロールペイン内で JTableHeader を交換しても古い見出しが表示される。 | 現在の見出しを使っているスクロールペインだけを更新。交換・解除と独自の見出しを保持する場合を確認。 |
| [JDK-6559105](https://bugs.openjdk.org/browse/JDK-6559105) | 列幅変更カーソルが UI 切替後もヘッダーに残る。 | ハンドラが設定したカーソルを UI 解除時に元へ戻し、手形カーソルを明示指定した場合を検証。 |
| [JDK-4408424](https://bugs.openjdk.org/browse/JDK-4408424) | 表見出しのアクセシブルな子の位置が描画部品の原点になり、高さが 0 になる。 | getHeaderRect から位置・寸法・境界を取得し、第2列の3つの結果を照合。 |
| [JDK-8288887](https://bugs.openjdk.org/browse/JDK-8288887) | 上下配置のタブでスクロールボタンが左側の余白を基準に右端からずれる。 | 右側の余白を使い、左右の余白が20・3のときの右端を確認。 |
| [JDK-8214190](https://bugs.openjdk.org/browse/JDK-8214190) | 無効なボタンが複数解像度アイコンの個別画像からのフレーム通知を無視する。 | 解像度別画像も同一性で照合。大小の画像からの通知を受け、無関係の画像は拒否することを確認。 |
| [JDK-6459788](https://bugs.openjdk.org/browse/JDK-6459788) | 表のセル描画器で updateUI 時に指定色が消える。 | 選択状態の描画後も利用者が設定した通常色を保持し、UIResource の色だけをリセット。 |
| [JDK-6618963](https://bugs.openjdk.org/browse/JDK-6618963) | 制約付きの add で JMenu の子がポップアップに入らない。 | addImpl をポップアップに委譲し、名前・制約・位置を指定した追加順を確認。 |
| [JDK-8358551](https://bugs.openjdk.org/browse/JDK-8358551) | メニューのアクセシビリティ操作で深い階層の子を選択していると、指定した階層が解除されない。 | 指定した子以降を選択経路から外し、ポップアップだけなら選択数を 0 とする。全解除時の親経路も検査。 |
| [JDK-6618068](https://bugs.openjdk.org/browse/JDK-6618068) | HTML の font や div の 11px が不正な数値属性になったり欠落したりする。 | 埋め込みタグとブロック要素の両方で単位を保持し、スタイルとして出力する。 |
| [JDK-6519105](https://bugs.openjdk.org/browse/JDK-6519105) | HTML フォームの GET で旧クエリやフラグメントの末尾に新しいクエリを連結していた。 | クエリだけを置換しフラグメントは末尾に保持。送信を無効にして、送信先省略・相対 URL・POST のイベントを確認。 |
| [JDK-6745693](https://bugs.openjdk.org/browse/JDK-6745693) | CSS の 10pt が HTML の数値用 size 属性にそのまま出力される。 | 単位付きサイズはスタイルとして保存し、従来の数値指定も保持することを確認。 |
| [JDK-6626034](https://bugs.openjdk.org/browse/JDK-6626034) | 空白なしのカンマで並べた CSS セレクタが反映されない。 | カンマごとに規則を区切りタグ名だけ小文字にする。空白の混在とクラス名の大小区別を確認。 |
| [JDK-6724188](https://bugs.openjdk.org/browse/JDK-6724188) | 文字列で渡した HTML の meta に文字コード指定があると本文が消える。 | setText 中だけ文字コードの再解釈を抑止し、元の文書プロパティを復元。日本語の本文を確認。 |
| [JDK-8342302](https://bugs.openjdk.org/browse/JDK-8342302) | ボタンを押したままフォーカスを失うと解放前にアクションが発火する。 | フォーカス喪失時はアームを解除してから押下を解除する。通常クリックが1回発火することも確認。元のモーダル画面でのキー入力は未検証。 |
| [JDK-6371670](https://bugs.openjdk.org/browse/JDK-6371670) | DocumentFilter で文字数が変わると DefaultEditorKit.read の次の挿入位置がずれる。 | 挿入後の実際の文書長から位置を求める。既存文字の間でタブを削除・展開し、4096文字境界をまたぐ改行も確認。 |
| [JDK-4626900](https://bugs.openjdk.org/browse/JDK-4626900) | StyledDocument の取り消し線が RTF の保存で失われる。 | RTF の strike を StyleConstants.StrikeThrough と対応させ、装飾あり・なしの隣接する文字を往復確認。 |
| [JDK-6369090](https://bugs.openjdk.org/browse/JDK-6369090) | Motif のファイル選択でディレクトリを変更しても旧一覧のスクロール位置が残る。 | ディレクトリとファイルの両方の表示位置を先頭に戻す。スクロール済みの両リストで確認。 |
| [JDK-6180929](https://bugs.openjdk.org/browse/JDK-6180929) | 仮想フォルダの上位階層がファイル選択欄に表示されない。 | Metal と Nimbus で独自 FileSystemView の親を辿り、階層とインデントを決定。仮想ルートと選択先が並ぶことを確認。 |
| [JDK-6463898](https://bugs.openjdk.org/browse/JDK-6463898) | KeyboardFocusManager を交換すると内部フレームが直近のフォーカス所有者を記憶しない。 | 管理終了の通知時に監視先を移す。連続した2回の交換で異なる子へのフォーカスを検証。 |
| [JDK-6660836](https://bugs.openjdk.org/browse/JDK-6660836) | 右から左に配置したツリーで編集開始時にアイコンが左へ移る。 | 編集コンテナにツリーの向きを設定し、同一エディタで左右を切り替えたときの入力欄の位置を検査。 |
| [JDK-6717787](https://bugs.openjdk.org/browse/JDK-6717787) | 親の待機カーソルを列幅変更後もヘッダーが保持してしまう。 | JDK-6290972 と同じ継承経路。列幅変更中に親が別のカーソルへ切り替わる場合を確認。 |
| [JDK-6290972](https://bugs.openjdk.org/browse/JDK-6290972) | 表の列境界を通過した後、ヘッダーに親の古いカーソルが残る。 | 境界に入った時点で明示指定だけを保存し、継承の場合は現在の親に従う。十字から標準への変更を検証。 |
| [JDK-6386677](https://bugs.openjdk.org/browse/JDK-6386677) | 第5列を選択中に第1列を第2列へ動かすと、選択通知が3回発生してリード位置が変わった。 | 移動区間に選択・アンカー・リードがない場合は選択モデルを変更せず、往復しても位置と選択を保持。 |
| [JDK-6754151](https://bugs.openjdk.org/browse/JDK-6754151) | JFormattedTextField と Enter 動作を変更した派生クラスを併用すると、先に生成した方の動作が共有された。 | 既定のアクション表をエディタごとに生成し、両方の生成順で Enter 動作を確認。 |
| [JDK-6893623](https://bugs.openjdk.org/browse/JDK-6893623) | UIDefaults のキーの反復中に遅延値を取得すると ConcurrentModificationException が発生した。 | 反復開始時のキーを順に返す。キー集合には元の表の変更を反映し、反復子による削除も確認。 |
| [JDK-4725009](https://bugs.openjdk.org/browse/JDK-4725009) | 選択した最終列を移動すると選択リスナーから最終列を参照できなかった。 | 選択の削除通知まで移動前の列を保持し、移動先で選択が復元されることも確認。 |
| [JDK-6298089](https://bugs.openjdk.org/browse/JDK-6298089) | 表見出しを一度に数列分ドラッグしても隣の列までしか動かなかった。 | 通過した列の幅から移動先を決め、一度の通知で移動する。左右両方向とドラッグ中の列削除を確認。 |
| [JDK-6665817](https://bugs.openjdk.org/browse/JDK-6665817) | 表ヘッダーにドラッグ列が残ったまま表構造を変更すると再描画で例外になる。 | SynthTableUI で再構築前の列が現在の列モデルになければ描画を省略。Nimbus で fireTableStructureChanged 後の描画を確認。 |
| [JDK-6586009](https://bugs.openjdk.org/browse/JDK-6586009) | 列ドラッグ中に列を削除すると SynthTableUI が列番号 −1 で描画して例外になる。 | 削除済みの列の再描画を省く。GTK と共通の処理を Nimbus のオフスクリーン描画で確認。 |
| [JDK-6435962](https://bugs.openjdk.org/browse/JDK-6435962) | 通知中の再編集でロック取得が拒否されると、呼び出し元が持つロックまで解除される。 | 文書とビューの読み書きロックを取得してから try に入る。再編集を拒否した後の所有者と、編集完了時の解放を確認。 |
| [JDK-4891518](https://bugs.openjdk.org/browse/JDK-4891518) | 行別の高さを設定した JTable が SizeSequence の NotSerializableException で保存できない。 | JTable 専用の内部クラスで高さの配列を保存・復元。復元後のセル位置と高さの再変更を確認。 |
| [JDK-8328977](https://bugs.openjdk.org/browse/JDK-8328977) | JEditorPane の同期読み込み開始時に先行する非同期読み込みが残る。 | ワーカーの交換を同期し、先行処理をキャンセルして古い表示・スクロール・通知を抑止。待機中の読み込みから同期処理への切り替えを確認。 |
| [JDK-4893572](https://bugs.openjdk.org/browse/JDK-4893572) | JFileChooser.setSelectedFile(null) で解除前のファイル名が残る。 | 以前の選択名と一致するときだけ消去。Metal・Nimbus・Motif で別の入力名を残す場合も確認。 |
| [JDK-7110156](https://bugs.openjdk.org/browse/JDK-7110156) | ディレクトリー内に移動して同じフォルダーを再選択すると、親フォルダーが承認される。 | ディレクトリー変更通知だけの場合にも選択先が直下ならその名前を維持。Metal・Nimbus・Motif で承認後のファイルを検証。 |
| [JDK-6616210](https://bugs.openjdk.org/browse/JDK-6616210) | Motif のファイル選択でルートにも親を表す .. が現れる。 | BasicDirectoryModel で FileSystemView.isRoot を調べ、ルートでは親項目を省く。ルートと下位ディレクトリーの両方を確認。 |
| [JDK-6573293](https://bugs.openjdk.org/browse/JDK-6573293) | JFileChooser のフォルダー限定モードでも開くボタンの説明がファイル用のまま。Metal のニーモニックは OpenJDK 25 でも設定済み。 | 開くボタンの説明を選択モード変更時にも更新する。Metal・Nimbus・Motif で切り替えと明示した説明の保持を確認。 |
| [JDK-6522565](https://bugs.openjdk.org/browse/JDK-6522565) | 1 億 2,800 万行の固定セル JList で推奨高さが負になり、縦スクロールバーが消える。 | BasicListUI の寸法とセル座標の積を long で計算して int の範囲内に収めた。縦と折り返しで検証。最大座標を超える各行を個別にスクロールできる保証はない。 |
| [JDK-8224098](https://bugs.openjdk.org/browse/JDK-8224098) | Nimbus の JList に DefaultListCellRenderer を指定すると、選択行の配色がラベルの既定色で上書きされた。 | セル描画中にアプリケーションのレンダラーがリストから取得した UIResource 色を尊重する。標準と差し替え後の選択・非選択行、独自の選択色を画素で確認した。 |
| [JDK-7168287](https://bugs.openjdk.org/browse/JDK-7168287) | Nimbus の UIDefaults.getUIClass が ComboBoxUI に対して ComponentUI の派生クラスではない SynthLookAndFeel を返していた。 | Synth の標準 UI を実際のデリゲートクラスに対応付け、UIDefaults 側も型を検査する。ComboBoxUI、標準の各 UI の型と生成メソッド、不正な登録を確認した。 |
| [JDK-6733142](https://bugs.openjdk.org/browse/JDK-6733142) | Synth のツールバーが子の推奨サイズを常に使い、最小サイズまで縮めれば収まる部品がはみ出した。 | 最小サイズまでの余裕に応じて不足分を配分し、余った幅や高さだけを glue に割り当てた。Nimbus で横・縦、右から左への配置、最小サイズ未満の場合を確認した。 |
| [JDK-8156776](https://bugs.openjdk.org/browse/JDK-8156776) | リスト・表・ツリーの標準レンダラーは icon の変更通知を抑止するが、setIcon の BeanProperty は通知ありと示していた。 | 3 種のレンダラーで setIcon の bound を false と明示。OpenJDK 25 と変更前の同梱版で不一致を再現し、変更後は JLabel と BasicComboBoxRenderer を含む 5 種で注釈と実際の通知回数が一致することを確認した。 |
| [JDK-8167270](https://bugs.openjdk.org/browse/JDK-8167270) | DefaultStyledDocument が初期段落と葉を直接作り、サブクラスの要素生成メソッドを呼ばない。 | 初期要素も createBranchElement と createLeafElement を通して生成し、例外時も書き込みロックを解放する。 |
| [JDK-8001423](https://bugs.openjdk.org/browse/JDK-8001423) | SmallAttributeSet の比較で直接定義した属性と親由来の属性が混同され、比較の対称性とハッシュ値の整合性が崩れる。 | 直接定義したキーと値を照合し、SimpleAttributeSet と同じ規則でハッシュを計算する。 |
| [JDK-6324007](https://bugs.openjdk.org/browse/JDK-6324007) | HTML とは別のディレクトリに置いた CSS から相対指定した背景画像が表示されない。 | background の短縮記法でも展開後に CSS ファイルの位置から参照先を決める。 |
| [JDK-6212300](https://bugs.openjdk.org/browse/JDK-6212300) | 外部 CSS の background-image の相対 URL が HTML ファイルの位置を基準に解釈された。 | スタイルシート読み込み時の URL で背景画像を解決する。 |
| [JDK-6621837](https://bugs.openjdk.org/browse/JDK-6621837) | SPAN.BLUE が span.blue に変換され、クラス BLUE に一致しない。 | タグ名だけを小文字化し、クラス名と ID の大文字と小文字を区別する。 |
| [JDK-6483866](https://bugs.openjdk.org/browse/JDK-6483866) | HTML 要素に id と class を同時に指定すると、連結したスタイルシートで class の規則が外れる。 | 要素と祖先の検索キーに両方を含め、後から規則を追加した場合も各属性を照合する。 |
| [JDK-6461998](https://bugs.openjdk.org/browse/JDK-6461998) | HTMLWriter が属性値中の二重引用符やアンパサンドなどをそのまま出力し、option の値は空白で切れる。 | 通常の属性と option の値を二重引用符で囲み、特殊文字を文字参照に変換する。 |
| [JDK-7124398](https://bugs.openjdk.org/browse/JDK-7124398) | 編集可能な JComboBox にタイトル枠を付けると内容に必要な高さと枠の高さが合わなくなる。外枠変更後も旧最小寸法を使用していた。 | 枠の変更時に最小寸法のキャッシュを無効にし、枠の追加・解除とも内容領域の高さを維持する。 |
| [JDK-6456850](https://bugs.openjdk.org/browse/JDK-6456850) | HTML 表示の上余白で viewToModel2D が位置 1 を返す一方で Bias が null になる。 | 非表示の HEAD から本文先頭へ移る場合に Forward を明示する。 |
| [JDK-6262706](https://bugs.openjdk.org/browse/JDK-6262706) | サイズ変更禁止の JInternalFrame でも Ctrl+F8 のサイズ変更アクションが有効。 | 開始時と矢印操作時に isResizable を確認し、変更禁止のフレームを操作対象から除外する。 |
| [JDK-4765336](https://bugs.openjdk.org/browse/JDK-4765336) | 最後の選択フレームを削除しても JDesktopPane.getSelectedFrame がそのフレームを返す。 | 削除後に所属を確認して選択を解除し、別フレームの削除とアイコン化では選択を保つ。 |
| [JDK-6815439](https://bugs.openjdk.org/browse/JDK-6815439) | 内容のないタブを削除すると後続の HTML タイトルと表示用 View の対応がずれる。 | 子の削除イベントが発生しない場合も削除したタブの位置を UI に伝え、タイトルの表示とニーモニックを更新する。 |
| [JDK-6251014](https://bugs.openjdk.org/browse/JDK-6251014) | 編集可能な JComboBox の独自エディターが null を返すとフォーカス移動時に選択が残る。 | 一時的な移動を除き、変更された null を編集結果として反映する。 |
| [JDK-6886901](https://bugs.openjdk.org/browse/JDK-6886901) | JComboBox のモデル交換で選択が変わっても ItemListener に通知されない。 | モデルの変更後に旧選択の解除、新選択の順に通知し、同値の項目には通知しない。 |
| [JDK-6890942](https://bugs.openjdk.org/browse/JDK-6890942) | JComboBox.setEnabled は状態変更時に二重に、同値の再設定でも一度通知した。 | JComponent の変更通知を使い、実際に状態が変わったときだけ一度通知する。 |
| [JDK-6411225](https://bugs.openjdk.org/browse/JDK-6411225) | 右から左の JTextArea を囲むスクロール領域の高さを変えると横バーの端が縦バーと重なる。 | 縦バーが現れたり消えたりする高さを往復しても横バーをビューポートの枠に合わせる。 |
| [JDK-8139214](https://bugs.openjdk.org/browse/JDK-8139214) | 右から左に配置した JScrollPane で、横バーの表示後に縦バーが必要になると横バーが左にずれる。 | 縦バーの要否が決まった後のビューポート境界から横バーの位置と幅を計算する。 |
| [JDK-6921680](https://bugs.openjdk.org/browse/JDK-6921680) | HTML の水平線で size=1 と size=2 の推奨高さがどちらも余白込みで8画素になった。 | 明示された1画素を維持し、未指定・不正値では従来の2画素を使用。htmlControls で高さの差を確認。 |
| [JDK-8295248](https://bugs.openjdk.org/browse/JDK-8295248) | HTML の複数選択で4番目を選びリセットすると、初期選択がないのに2番目が選択された。 | 選択の解除に clearSelection を使い、初期選択だけ復元。htmlControls で初期選択なしと複数指定を確認。 |
| [JDK-7050995](https://bugs.openjdk.org/browse/JDK-7050995) | StyleSheet.getRule が名前属性のない親要素で NullPointerException。 | 無名の親を照合対象から外し、対象タグがなければ該当規則なしとする。unnamedAncestor で段落の文字色の適用も確認。 |
| [JDK-6450197](https://bugs.openjdk.org/browse/JDK-6450197) | JLabel、JButton、JTableHeader を直列化すると元の部品の ToolTipManager 登録が1から0に減った。 | 保存前に登録されていた部品のリスナーを復元。tooltipSerialization で再保存時の重複防止と手動で解除した状態の保持を確認。 |
| [JDK-6600657](https://bugs.openjdk.org/browse/JDK-6600657) | JTable のセル間の余白を押すと、エディターの外側でも編集が始まった。 | 表からのマウス押下ではエディターの配置範囲を照合。tableMargins で余白とセル内部の操作を確認。 |
| [JDK-6595854](https://bugs.openjdk.org/browse/JDK-6595854) | JTableHeader の列幅変更境界をクリックすると並べ替えも実行された。 | サイズ変更可能な境界でのみソートを抑制。tableMargins でサイズ変更無効時のソートも確認。 |
| [JDK-6488342](https://bugs.openjdk.org/browse/JDK-6488342) | 同じデータと行選択を共有する2つの JTable で先頭行を削除すると、選択位置が3から1へ二重に移動した。 | AbstractTableModel を共有するソートなしの表では選択モデルごとに1回だけ補正。sharedSelection で挿入・削除、独立した選択、共有解除を確認。 |
| [JDK-6481977](https://bugs.openjdk.org/browse/JDK-6481977) | 行を追加してコンボボックスを再利用すると、候補にない値のセルに直前の選択が残った。 | 選択専用エディターで値を受理できなかった場合は選択を解除。tableCombo で前行と同じ候補の再選択と自由入力の保持を確認。 |
| [JDK-4109871](https://bugs.openjdk.org/browse/JDK-4109871) | JTable のコンボボックスで Alt＋↓ を押すとリストが開かず編集が終了した。 | 閉じているリストは開き、開いた後の確定動作は維持。tableCombo でキー割り当て、編集継続と確定を確認。 |
| [JDK-6244702](https://bugs.openjdk.org/browse/JDK-6244702) | HTML 表のセルを交換した直後、再配置前の座標照会で null の領域を参照する。 | TableView の行が未配置セルを飛ばすようにし、無効なヒットを返さないことを確認した。 |
| [JDK-5108757](https://bugs.openjdk.org/browse/JDK-5108757) | 配置前の HTML 段落の可視性や最小幅を調べると論理ビューが未生成で例外になる。 | 未接続の段落は非表示で最小幅 0 として扱い、配置前でも照会可能にした。 |
| [JDK-8302778](https://bugs.openjdk.org/browse/JDK-8302778) | SwingWorker の一括通知で先頭の処理が例外を投げると後続の通知が失われる。 | 後続を順に処理してから最初の実行時例外を再送出し、追加の例外も抑制例外として保持する。通知順と例外の両方を確認した。 |
| [JDK-6945392](https://bugs.openjdk.org/browse/JDK-6945392) | JLabel の HTML フォームを送信すると JEditorPane への変換に失敗する。 | 送信先のエディターと HTML キットがある場合のみ送信を処理し、閉じタグのないフォームを含むラベルで確認した。 |
| [JDK-6574372](https://bugs.openjdk.org/browse/JDK-6574372) | 書体名の引用符により BasicHTML が生成した CSS で Unclosed の例外が出る。 | 書体名を引用し、バックスラッシュと二重引用符をエスケープした。単一引用符を含む名前で JLabel を描画した。 |
| [JDK-6633264](https://bugs.openjdk.org/browse/JDK-6633264) | クリップ未設定の Graphics へ HTML ビューを描画すると BoxView で NullPointerException が発生する。 | クリップ未指定を描画制限なしとして扱い、BufferedImage に文字が描画されることを確認した。 |
| [JDK-4934656](https://bugs.openjdk.org/browse/JDK-4934656) | Motif の内部フレームで最小化と最大化のツールチップが欠落する。 | UIManager の翻訳済み文言を使い、状態変更時は復元表示に更新する。両ボタンの通常時の文言を確認した。 |
| [JDK-4488436](https://bugs.openjdk.org/browse/JDK-4488436) | Motif の内部フレームが右から左の表示に切り替えてもタイトルバーの配置が変わらない。 | 向きに合わせて各ボタンとタイトルを左右反転し、システムメニューの起点も揃えた。左右の配置と幅を比較した。 |
| [JDK-6321570](https://bugs.openjdk.org/browse/JDK-6321570) | 日付の範囲を 1 日に制限したスピナーで先頭の年を動かせず、初回の増分操作を無視する。 | 先頭に選択範囲がなく、先頭フィールドを両方向とも動かせない場合にはモデルの刻みを維持する。分が進み、年の明示選択では範囲を越えないことを確認した。 |
| [JDK-6479103](https://bugs.openjdk.org/browse/JDK-6479103) | 外観更新が JTextArea のキャレット追従設定を初期値に戻す。 | UI が交換する標準キャレットの追従設定を引き継ぎ、ALWAYS_UPDATE、NEVER_UPDATE とアプリ独自のキャレットの維持を確認した。 |
| [JDK-4735839](https://bugs.openjdk.org/browse/JDK-4735839) | Word の RTF で highlight の背景色が消える。右揃え単独の消失は再現しなかった。 | 読み書きで背景色に highlight を使用し、色番号 0 と plain で解除する。黄色と背景なしの切替、右揃えを往復確認した。 |
| [JDK-6342337](https://bugs.openjdk.org/browse/JDK-6342337) | JSpinner がエディターに追加した無効なボタンを有効にしてしまう。 | 標準入力欄の有効状態を連動させつつ、独自の子部品には伝播させない。取り付け直後と再有効化後に確認した。 |
| [JDK-6427290](https://bugs.openjdk.org/browse/JDK-6427290) | DocumentFilter を設定した JTextField で改行が残る。 | PlainDocument の改行置換をフィルター経由の置換と挿入にも適用し、複数行の JTextArea では改行を保持した。 |
| [JDK-8011005](https://bugs.openjdk.org/browse/JDK-8011005) | 無効化と読み取り専用への切替後に再び入力可能にしてもキャレットが非表示のままになる。 | 有効化と編集可否変更の両方でフォーカス中のキャレットを更新し、再有効化後の表示を確認した。 |
| [JDK-8299048](https://bugs.openjdk.org/browse/JDK-8299048) | フォーカスを保持したまま読み取り専用を解除するとキャレットの点滅が再開しない。 | 編集可否の変更時にもフォーカス取得時と同じ点滅状態を適用し、250 ms のタイマーが再始動することを確認した。 |
| [JDK-6221596](https://bugs.openjdk.org/browse/JDK-6221596) | RTF の保存・再読込ごとに空段落が増える。 | 実データを含まない末尾要素を出力から除き、空文書と末尾改行が一つ・二つの文書を繰り返し往復して確認した。 |
| [JDK-6812858](https://bugs.openjdk.org/browse/JDK-6812858) | RTFEditorKit.read が指定位置を無視して文末に挿入する。 | 指定位置から実際の挿入長だけ進め、ストリームと Reader の両方で途中挿入、太字、範囲外の拒否を確認した。 |
| [JDK-6429713](https://bugs.openjdk.org/browse/JDK-6429713) | RTF の段落設定を初期化しても前段落の左インデントが残る。 | 段落属性の初期化先を修正し、左インデントが 28.4 から 0 に戻ることを確認した。 |
| [JDK-4479990](https://bugs.openjdk.org/browse/JDK-4479990) | RTF のタブ位置が表示用の段落属性に反映されない。 | 読み込んだタブ位置を StyleConstants の TabSet に設定し、二つの位置と揃え・リーダーを確認した。 |
| [JDK-4304521](https://bugs.openjdk.org/browse/JDK-4304521) | 標準の TabSet を指定しても RTF 出力にタブ位置が書かれない。 | 標準属性からタブ位置、右揃え、点リーダーを出力し、従来のタブ配列にも対応した。 |
| [JDK-8060136](https://bugs.openjdk.org/browse/JDK-8060136) | 整数スピナーを初期化後に Short へ変更するとステップ操作が失敗する。 | 明示指定がないときに現在のモデルの数値型を使い、Short の増分と直接入力を確認した。 |
| [JDK-5067114](https://bugs.openjdk.org/browse/JDK-5067114) | 年を表示しない JSpinner.DateEditor で日を進めると年が 1970 に戻る。 | 表示が未編集で範囲内なら元の日時を保持し、日だけ進めても年と時刻が残ることを確認した。 |
| [JDK-6593610](https://bugs.openjdk.org/browse/JDK-6593610) | 日付スピナーの kk を選んで進めると日が変わる。 | 1～24 時表記を Calendar.HOUR_OF_DAY に対応させ、時の増分と再選択を確認した。 |
| [JDK-6472844](https://bugs.openjdk.org/browse/JDK-6472844) | 選択・展開した兄弟を一括削除すると先に削除した TreePath が展開履歴に再登録される。 | 対象の子と子孫の選択を一括解除し、削除した両方の展開履歴が消え、残した兄弟の選択が維持されることを確認した。 |
| [JDK-8401004](https://bugs.openjdk.org/browse/JDK-8401004) | 大規模ツリーのスクロール調整中に UI を交換すると旧タイマーが破棄済みのツリーにアクセスする。 | BasicTreeUI のコンポーネントリスナーを外す時点でタイマーを停止し、UI 交換後に動作しないことを確認した。 |
| [JDK-8305918](https://bugs.openjdk.org/browse/JDK-8305918) | 明示的な null 値を含む SimpleAttributeSet の比較が NullPointerException になる。 | 値の一致とキーの有無を区別し、比較、包含判定、同値属性の削除を確認した。 |
| [JDK-6582564](https://bugs.openjdk.org/browse/JDK-6582564) | 同一モデルと TableRowSorter を使う 2 つの JTable で、並べ替え後の行挿入が二重に処理され配列境界を超えた。 | DefaultRowSorter の処理済み行数を照合し、同じ件数変更を再送しないようにした。末尾・途中への追加と連続削除で両表の行数と値を確認。 |
| [JDK-8282424](https://bugs.openjdk.org/browse/JDK-8282424) | HTML の番号付きリストでは、本文のアンチエイリアスを有効にしても番号に反映されなかった。 | 幅の計測と文字描画にホストコンポーネントを渡した。番号だけを描き、半透明画素が無効時にゼロ、有効時に正となることを確認。 |
| [JDK-8282423](https://bugs.openjdk.org/browse/JDK-8282423) | HTML の箇条書き記号は本文のアンチエイリアスを無効にしても半透明の輪郭が残った。 | テキストの設定に従い、記号専用の描画コンテキストで描いた。設定の有無による輪郭の違いと呼び出し側の設定保持を確認。 |
| [JDK-6852579](https://bugs.openjdk.org/browse/JDK-6852579) | Nimbus の HTML 表示でスタイルシート設定後にフォントを null にすると BasicEditorPaneUI.updateCSS が例外を投げた。 | フォント解除時に基準サイズとフォント属性を解除し、再設定後の表示サイズとリンクの保持を確認。 |
| [JDK-6459965](https://bugs.openjdk.org/browse/JDK-6459965) | セクションに AsyncBoxView を使うと、子の setParent 中の通知が状態の登録より先に届き NullPointerException になった。 | 未登録の子は直後にキューへ入る初回レイアウトに任せた。AsyncBoxView を直接使うエディターで確認。 |
| [JDK-6740328](https://bugs.openjdk.org/browse/JDK-6740328) | ZoneView が大きさを見積もる一時ビューから通知が届くと、登録されていない子の状態を参照して NullPointerException が発生した。 | AsyncBoxView で登録済みの同じ子からの通知だけを処理する。ZoneView を使うエディターで複数行の読み込みとサイズ取得を確認。 |
| [JDK-8371478](https://bugs.openjdk.org/browse/JDK-8371478) | 親なしの JOptionPane を閉じた直後、閉じる通知が処理される前に JFileChooser を開くと、両方を閉じても共有の親フレームが displayable のまま残った。 | 共有フレームを使うファイル選択ダイアログでも終了リスナーを登録した。Xvfb 上で OpenJDK 25・修正前の同梱版では true、修正後は false と確認。 |
| [JDK-4515027](https://bugs.openjdk.org/browse/JDK-4515027) | 文字列の入力プロンプトを持つ JOptionPane のダイアログ説明と入力欄のアクセシブルな名前が null だった。 | 文字列のメッセージをダイアログの説明に用い、生成されたラベルと入力部品を関連付けた。Xvfb 上で説明とラベルの参照先を確認。 |
| [JDK-6730932](https://bugs.openjdk.org/browse/JDK-6730932) | ファイル選択画面で chooser に付いた説明が JDialog 自体にはなく、支援技術から参照できなかった。 | ダイアログのアクセシブルな説明にもタイトルを設定し、Xvfb 上で確認。 |
| [JDK-8047701](https://bugs.openjdk.org/browse/JDK-8047701) | 独自フィルターを追加して「すべてのファイル」を選択した後に updateUI を行うと、先頭位置と選択が失われた。 | 既存の位置で新しい UI のフィルターに置き換え、選択中なら選択も引き継ぐ。独自フィルターの選択も検証。 |
| [JDK-8398001](https://bugs.openjdk.org/browse/JDK-8398001) | BasicDirectoryModel で一覧全体を削除すると、100 件で 5,050 回、1,000 件で 500,500 回の equals がイベント処理スレッドで発生した。 | 既知の連続区間を subList で削除。比較回数はどちらも 0 回になり、部分削除でも前後の項目が残ることを確認。 |
| [JDK-8015747](https://bugs.openjdk.org/browse/JDK-8015747) | HTMLDocument.insertBeforeEnd で head に追加した meta 要素が出力されなかった。 | 断片解析時に暗黙の head を生成できる場合は最初の meta を受け入れる。title、本文と追加した属性を保持し、head 内に出力することを確認。 |
| [JDK-6622061](https://bugs.openjdk.org/browse/JDK-6622061) | 空セルを二つ含む表を HTML に書き戻すと末尾のセルや空段落が失われ、反復時に表も消えた。 | 全文出力時は文書終端だけを含むブロックも走査し、終端文字自体は書かずにインデントを合わせた。空段落の有無別に 3 回の読み書きを確認。 |
| [JDK-4907759](https://bugs.openjdk.org/browse/JDK-4907759) | RTF の ANSI 16 進エスケープでユーロやダッシュなどが別の文字になるか欠落した。 | 既定の ANSI と ansicpg1252 に [Windows-1252 の対応表](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT)を使用。読み取りと書き戻し後の文字列を確認した。 |
| [JDK-6505521](https://bugs.openjdk.org/browse/JDK-6505521) | 読み取り専用の HTML ペインを直列化・復元しマウスを移動すると、LinkController の作業配列が null で例外が発生した。 | リンクのマウス処理で必要な位置情報用配列を遅延初期化する。 |
| [JDK-6490806](https://bugs.openjdk.org/browse/JDK-6490806) | HTML の ImageView と HRuleView の modelToView に範囲外の位置を渡すと null が返った。 | 範囲外では位置を含む BadLocationException を送出し、開始・終了位置は引き続き座標に変換する。 |
| [JDK-6250409](https://bugs.openjdk.org/browse/JDK-6250409) | 変更したテキストをアクセシビリティのイベントから取得できなかった。 | JTextComponent で挿入・削除の範囲と文字列を送る。文書差し替えと、パスワード欄ではマスクした文字列だけを通知することを試験した。 |
| [JDK-7085385](https://bugs.openjdk.org/browse/JDK-7085385) | JTextField と JTextArea で削除・置換時に文字列が通知されず、位置だけ通知された。 | [変更通知の仕様](https://docs.oracle.com/en/java/javase/25/docs/api/java.desktop/javax/accessibility/AccessibleContext.html#ACCESSIBLE_TEXT_PROPERTY)に従い AccessibleTextSequence で新旧の文字列を通知する。フィルターによる削除のみの置換も確認。 |
| [JDK-6386286](https://bugs.openjdk.org/browse/JDK-6386286) | JSplitPane の左右のラベルのみがアクセシブルな子になり、仕切りの位置を取得できなかった。 | BasicSplitPaneDivider を SEPARATOR として公開し、親と表示範囲を照合した。 |
| [JDK-6313140](https://bugs.openjdk.org/browse/JDK-6313140) | 空の JTree でルートを表示すると、取得できる子がないのに 1 件と返した。モデル未設定では選択数の取得も失敗した。 | ルートやモデルがない場合は子・選択を空として扱う。報告の null ノードに関連する公開 API の例で確認した。 |
| [JDK-4951355](https://bugs.openjdk.org/browse/JDK-4951355) | JFileChooser のフォルダー作成で既定名の連番が 99 に達すると、空き名があっても IOException が発生した。 | 空き名まで探索する。書式が同じ名前を繰り返す場合は停止する。Linux で 102 個のフォルダー作成を確認した。 |
| [JDK-6439213](https://bugs.openjdk.org/browse/JDK-6439213) | HTML のボタンやラベルの文字領域外でも文字位置が返る。 | 文字の矩形に含まれる点だけを有効とし、領域外は -1 を返す。 |
| [JDK-6439216](https://bugs.openjdk.org/browse/JDK-6439216) | HTML の文字の幅が 0 と報告される。 | 文字の両端から矩形を求める。範囲外は AbstractButton では空矩形、JLabel では null を返す。 |
| [JDK-6442024](https://bugs.openjdk.org/browse/JDK-6442024) | HTML の JEditorPane の支援機能を使うと直列化に失敗する。 | 支援機能用のツリーは直列化せず、復元後にエディターキットから取得する。 |
| [JDK-8360070](https://bugs.openjdk.org/browse/JDK-8360070) | 文末で直前の文字を問い合わせると null が返る。 | 文字単位の直前検索では文末を許可し、空文書や範囲外は null とする。パスワードのマスクは維持する。 |
| [JDK-6427772](https://bugs.openjdk.org/browse/JDK-6427772) | 支援機能経由で参照した項目を削除しても親メニューへの参照が残る。 | ポップアップの現在の親からメニューを求め、削除・付け替えに追従する。 |
| [JDK-8229817](https://bugs.openjdk.org/browse/JDK-8229817) | JLabel.setLabelFor の対象からラベルへの逆方向の関係が欠ける。 | LABELED_BY を公開し、再設定時には自動生成した古い関係を解除する。 |
| [JDK-8380790](https://bugs.openjdk.org/browse/JDK-8380790) | HTML 表示中の `JEditorPane` で `getAccessibleText()` を呼ぶたびに文書リスナーが増える。 | 同じ文書では支援機能用のオブジェクトを再利用し、文書の差し替え後は古い文書からリスナーを外す。 |
| [JDK-8390296](https://bugs.openjdk.org/browse/JDK-8390296) | Look and Feel が登録したキーが `UIManager.getDefaults().keySet()` にあっても `containsKey` は偽を返す。 | 遅延初期化する値を読み出さず、登録先の表も検索する。 |
| [JDK-8391985](https://bugs.openjdk.org/browse/JDK-8391985) | コンポーネントから外れた `View` で上下の移動先を求めると `NullPointerException` が発生する。 | 移動先がないことを示す `-1` を返す。 |
| [JDK-8393918](https://bugs.openjdk.org/browse/JDK-8393918) | `JList` の通常の文字列に含まれるタグが、コピー先で HTML として解釈される。 | HTML 形式のコピーでは通常の文字列をエスケープし、明示的な HTML とプレーンテキスト形式の内容は保持する。 |
| [JDK-6291631](https://bugs.openjdk.org/browse/JDK-6291631) | `JTable.rowAtPoint` が表の上端より 1 ピクセル上で 0 を返す。 | 固定行高でも可変行高でも負の Y 座標には −1 を返す。 |
| [JDK-6575588](https://bugs.openjdk.org/browse/JDK-6575588) | 編集中の行を削除しても `isEditing()` が真のままで、別の行へ書き込む恐れがある。 | 削除対象の編集を取り消す。手前の行を削除、挿入したときは編集行の位置を補正する。 |
| [JDK-4777756](https://bugs.openjdk.org/browse/JDK-4777756) | `fireTableDataChanged()` の後も以前のセルの編集が続く。 | モデル全体の更新時に古い編集を取り消す。 |
| [JDK-6669521](https://bugs.openjdk.org/browse/JDK-6669521) | `JTable.setEnabled(false)` の後もセルの編集欄が入力を受け付ける。 | 表を無効にしたときに編集中のセルを閉じる。 |
| [JDK-8299722](https://bugs.openjdk.org/browse/JDK-8299722) | 列追加の通知中に新しい列の `getComparator` を呼ぶと古い配列の範囲を超える。 | モデルに存在し、比較器が未設定の列として扱う。モデル外の列は引き続き拒否する。 |
| [JDK-8366188](https://bugs.openjdk.org/browse/JDK-8366188) | フィルタを適用した表で選択行の直前に行を挿入すると、新しい行も選択される。 | 元の行だけを選択したまま、選択の基準位置を維持する。 |
| [JDK-8156844](https://bugs.openjdk.org/browse/JDK-8156844) | `JComponent` の `alignmentX` と `alignmentY` を変更してもリスナーに通知されない。 | 変更前の値と 0～1 の範囲に補正した新しい値を通知する。実際の値が変わらない場合は通知しない。 |
| [JDK-8156778](https://bugs.openjdk.org/browse/JDK-8156778) | `JTabbedPane` のタブのアイコンを設定してもプロパティ変更の通知が届かない。 | 通常のアイコンと無効時のアイコンの変更をそれぞれ `iconAt` と `disabledIconAt` で通知する。 |
| [JDK-6482679](https://bugs.openjdk.org/browse/JDK-6482679) | `JTextArea.setTabSize(3)` の後に `read` で文書を読み込むとタブ幅が 8 に戻る。 | 明示したタブ幅を新しい文書に引き継ぐ。未指定なら文書自体の設定を使う。 |
| [JDK-6471791](https://bugs.openjdk.org/browse/JDK-6471791) | `SpinnerListModel` にない文字列を入力しても `JSpinner.commitEdit()` が正常に終了する。 | 候補にない場合は値を維持して `ParseException` を送出する。一致した場合はリスト内の元の型の値を確定する。 |
| [JDK-6220090](https://bugs.openjdk.org/browse/JDK-6220090) | `DefaultTableModel.newRowsAdded(null)` が NullPointerException を送出した。 | 全行を対象に列数を揃え、全行更新イベントを 1 回通知する。 |
| [JDK-6463646](https://bugs.openjdk.org/browse/JDK-6463646) | `GapContent.insertString` が末尾の暗黙の改行より後への挿入を受け付けた。 | 開始位置が length() 以上なら BadLocationException を送出する。 |
| [JDK-6583583](https://bugs.openjdk.org/browse/JDK-6583583) | `RowFilter.numberFilter` で型の異なる数値を比較すると、整数の差がオーバーフローしたり小数部が失われたりした。 | 整数は減算せず比較し、小数や多倍長の値を含む場合は精度を保って比較する。無限大と NaN も区別する。 |
| [JDK-6220071](https://bugs.openjdk.org/browse/JDK-6220071) | `DefaultTableModel.newRowsAdded` に全行を示す `TableModelEvent` を渡すと、最終行に 1 を足した値がオーバーフローし、追加した行の列数を調整しない。 | 全行を示す場合は行数を上限とし、追加した行の長さを列数に揃える。 |
| [JDK-4406437](https://bugs.openjdk.org/browse/JDK-4406437) | `JEditorPane.getEditorKit()` が既定のキットを生成したときに `install` を呼ばない。 | 生成時に一度だけ `install` を呼ぶ。 |
| [JDK-6512801](https://bugs.openjdk.org/browse/JDK-6512801) | HTML の順序付きリストで 52 番目の英字が `az` にならない。 | 各桁が 1～26 に収まるように計算する。52 番目は `az`、702 番目は `zz`、703 番目は `aaa` になる。 |

```sh
tools/low-load bash tests/compare-optional-java.sh swing
```

## 再現方法

リポジトリのルートで、JDK 11 以上の `javac` を使って実行する。引数を省略すると PATH 上の `java` を使う。複数の JDK を照合するには、各 `java` のパスを引数に並べる。

```sh
tools/low-load bash tests/probe-openjdk-issues.sh
```

[再現スクリプト](../tests/probe-openjdk-issues.sh) はバージョンと観測値を表示する。将来の JDK で修正された場合も差を読めるよう、問題のある出力を成功条件にはしていない。

| 対象 | 確認した OpenJDK |
| --- | --- |
| Matcher の領域末尾とサロゲートペア | 8u514、11.0.33.1、17.0.21.1、21.0.2、25.0.2 |
| GIF・BMP・JPEG の 2 成分出力 | 8u514、11.0.33.1、17.0.21.1、21.0.2、25.0.2 |
| TIFF・JRT | 11.0.33.1、17.0.21.1、21.0.2、25.0.2 |
| ZipFS・XSD・XSLT | 8u514、11.0.33.1、17.0.21.1、21.0.2、25.0.2 |
| Arrays.parallelSort | 8u514、11.0.33.1、17.0.21.1、21.0.2、25.0.2 |

<a id="parallel-sort"></a>

## 参照配列の parallelSort で同じキーの順序が逆転し、比較例外で完了待ちになる

上表の 5 版で `-Djava.util.concurrent.ForkJoinPool.common.parallelism=2` を指定し、次のコードを実行した。`fail` は通常の整列では `false`、例外の試験では `true` とする。例外の試験はタイムアウト付きの別プロセスで実行する。

```java
int n = 16385;
Integer[] a = new Integer[n + 2];
for (int i = 0; i < a.length; i++) a[i] = i;
java.util.Arrays.parallelSort(a, 1, n + 1, (x, y) -> {
    if (fail && (x == n / 3 || y == n / 3)) throw new IllegalStateException();
    return Integer.compare(x % 37, y % 37);
});
```

- 通常の整列では要素の集合とキーの昇順は正しいが、添字 8089 と 8090 に同じ剰余の 12450、18 がこの順に並んだ。安定ソートを期待した場合と 337 要素の位置が異なる。並列度 1 では一致した。
- 例外の試験では並列度 1 で呼び出し元に例外が返り、並列度 2 で 5 秒以内に完了しなかった。計測用の同期を除いた上の最小例でも、3 秒後のスレッドダンプで呼び出し元が `ForkJoinTask` の完了を待っていた。

[比較スクリプト](../tests/compare-array-parallel.sh) は参照側の順序の差を表示し、差があるときは `Arrays.sort` の安定な結果を期待値に使う。unjw は現在、逐次実行で同じキーの順序を保ち、比較例外を呼び出し元に返した。[並列実行の残課題](PLAN.md#todo-arrays)。

<a id="bundle-script-parent"></a>

## ResourceBundle で直前に使った地域の親バンドルが残る

[再現コード](../tests/fixtures/ValidationBundleCache.java) は [地域別プロパティ](../tests/fixtures/ValidationScriptProbe/) を使い、同じ文字体系のまま地域を変更してから元に戻す。OpenJDK 17.0.21.1、21.0.2、25.0.2 のすべてで以下の値を観測した。Jakarta Validation を使わずに再現する。

| ロケール | 初回の `region` | 途中で指定するロケール | 元に戻した後の `region` |
| --- | --- | --- | --- |
| `sr-Latn` | `-` | `sr-Latn-ME` | `sr_ME` |
| `zh-Hans` | `zh_CN` | `zh-Hans-TW` | `zh_TW` |

unjw はロケールに地域がなく文字体系がある場合、今回の候補順から親を確認してキャッシュを使う。地域を戻した後は `sr-Latn` で `-`、`zh-Hans` で `zh_CN` になる。すでに呼び出し元へ返したバンドルの親は変更しない。[回帰テスト](../tests/compare-bundle-script-parent.sh)では unjw のキャッシュを地域変更時に消去せず、毎回キャッシュを消去した OpenJDK 8・11・17・21・25 の結果と照合した。

[Validation の候補選択テスト](../tests/fixtures/ValidationScriptProbe.java) は地域を省略した 2 例を別の JVM で実行し、ロケールの照合とキャッシュの影響を分けて確認する。

<a id="zip-principal-listing"></a>

## OpenJDK 25 の ZipFS で所有者とグループを変更すると子が一覧から外れる

既存の ZIP で、明示的なディレクトリーの直下にファイルを 1 個だけ置く。`enablePosixFileAttributes=true` で開き、そのファイルの `setOwner`、`setGroup` を続けて呼ぶ。OpenJDK 25.0.2 では最初の変更で親の子リストから当該エントリーが外れる。次の変更で `ZipFileSystem.removeFromTree` が空の子リストの先頭に対して `equals` を呼び、`NullPointerException` を送出した。

unjw は所有者とグループをマウント内の属性として管理し、一覧と内容を維持する。閉じた後には引き継がない。[単一の子の回帰試験](../tests/fixtures/ZipPrincipalListingProbe.java) は unjw の期待動作を検査する。

<a id="zip-uri-8"></a>

## OpenJDK 8 で ZIP 名に空白があると URI から元の Path に戻せない

[再現コード](../tests/fixtures/ZipUriRoundTripProbe.java) は同じ内容の `plain.zip` と `sample files.zip` を `jar:` URI で開き、同一マウント内で `Paths.get(path.toUri())` を呼ぶ。実行には `tools/low-load bash tests/probe-zip-uri.sh` に各版の java 実行ファイルを指定する。

| ZIP 名 | 内部パス | 8u514 | 11.0.33.1・17.0.21.1・21.0.2・25.0.2 |
| --- | --- | --- | --- |
| `plain.zip` | `/one` と `/hello world` | 元のパスと一致 | 元のパスと一致 |
| `sample files.zip` | `/one` と `/hello world` | `FileSystemNotFoundException` | 元のパスと一致 |

ZIP 内の名前だけに空白があっても再現しない。正常時は元のファイルシステムと同一のオブジェクトが返る。Java 8 では既にエスケープされたファイル URI を再度エスケープするため、空白は `%2520` になる。unjw は Java 8 設定でも 11 以降と同じく一度だけエスケープし、元のマウントとパスに戻す。空白は `%20`、名前に含まれる文字列 `%20` は `%2520` として区別する。リテラルの `%20` と `#` を含む ZIP 名についても確認した。

<a id="jrt-uri-11"></a>

## OpenJDK 11 の JRT リソース URI と Path の変換

[再現コード](../tests/fixtures/JrtFileSystemProbe.java) は `String.class.getResource("String.class").toURI()` と同じ URI を `Paths.get` に渡し、実在するパスからの逆変換も調べる。JDK 11 以上を使い、`tools/low-load bash tests/probe-jrt-filesystem.sh` に確認したい各版の java 実行ファイルを指定する。

| OpenJDK | `Paths.get(URI.create("jrt:/java.base/java/lang/String.class"))` | 存在 | 実在するファイルの `toUri()` |
|---|---|---|---|
| 11.0.33.1 | `/java.base/java/lang/String.class` | なし | `jrt:/modules/java.base/java/lang/String.class` |
| 17.0.21.1・21.0.2・25.0.2 | `/modules/java.base/java/lang/String.class` | あり | `jrt:/java.base/java/lang/String.class` |

unjw では Java 11 の設定でも 17 以降と同じ変換を採用する。公開対象はアプリの仮想リソースにあるモジュールとクラスに限る。

全版でクラスのリソース URI は `jrt:/java.base/java/lang/String.class` だった。11 ではその URI を変換したパスから属性を読むと `NoSuchFileException` が発生する。全版で `/modules/java.base/java/lang/String.class` を直接開くと先頭の 4 バイトは `CA FE BA BE` となった。

<a id="jrt-attributes"></a>

## JRT の名前指定の属性取得で NOFOLLOW_LINKS が効かない

[再現コード](../tests/fixtures/JrtAttributesProbe.java)で OpenJDK 11・17・21・25 の `/packages/java.lang/java.base` を調べた。`NOFOLLOW_LINKS` を渡して `BasicFileAttributeView.readAttributes()` を呼ぶと `isSymbolicLink()` は真になる。同じリンクへの `Files.getAttribute(path, "isSymbolicLink", NOFOLLOW_LINKS)` はリンク先の値である偽を返す。型を指定した場合は `isRegularFile()` と `isSymbolicLink()` がともに真になる。unjw でもこの差を再現する。

<a id="xsd-required-attribute"></a>

## OpenJDK 11 で XSD の必須属性エラーが二度通知される

[XmlValidationEventsProbe](../tests/fixtures/XmlValidationEventsProbe.java) で、必須の `id` 属性を省略した `r` 要素の開始を `ValidatorHandler` に一度だけ通知する。`ErrorHandler.error` が例外を投げずに戻ると、OpenJDK 11.0.33.1 では同じ行番号 7 と同じ診断 `cvc-complex-type.4` が、出力先の `startElement` より前に二度届いた。8u514、17.0.21.1、21.0.2、25.0.2 では一度だけ届いた。unjw は Java 11 設定を含む全バージョンで、不足した必須属性ごとに一度だけ通知する。別の要素で同じ属性が不足した場合は、それぞれ通知する。

[複数の要素での比較](../tests/fixtures/DomSchemaErrorsProbe.java)では、必須属性が欠けた要素が3個ある文書に対して、DocumentBuilder と Validator はいずれも OpenJDK 11 で6回、OpenJDK 17 と unjw の Java 11・17 設定で3回通知した。Java 11 設定の比較では、[影響を受ける5本](../tests/xsd-reference.sh)に限り、参照用の Java に 17 以降を使う。比較スクリプトの引数か PATH に該当する Java がない場合は `UNJW_XSD_REFERENCE_JAVA` に実行ファイルのパスを指定する。

<a id="validation-dom-stax"></a>

## XSD 検証の DOM 出力と StAX 部分木

OpenJDK 8・11・17・21・25 の標準プロバイダーで以下の結果を確認した。

[XmlValidationIdProbe](../tests/fixtures/XmlValidationIdProbe.java) は `<entry key='a'/>` の `key` を `xs:ID` と宣言する。出力先を指定しない検証では入力の属性は ID にならない。入力文書そのものを `DOMResult` に指定すると `Attr.isId()` が真になり、`getElementById("a")` で要素を取得できる。一方、引数なしの `DOMResult` と、別の空文書を渡した `DOMResult` では共に `DOMException.NOT_FOUND_ERR`（コード 8）になる。OpenJDK 25 のスタックでは `DOMResultBuilder.startElement` から呼ばれる `ElementImpl.setIdAttributeNode` が例外を送出した。

[XmlValidationStaxProbe](../tests/fixtures/XmlValidationStaxProbe.java) の `subtree` は親要素を読み、次の `order` 開始イベントを残した `XMLEventReader` を `StAXSource` に渡す。`<order><count/></order>` は文書全体または `XMLStreamReader` の部分木なら検証に成功する。同じ部分木をイベントリーダーで検証すると `SAXException` となり、直後の `peek()` は `END_ELEMENT`（2）を返す。8・11 の診断では、子要素 `count` を期待した位置に再び `order` が現れたと報告される。

**unjw の互換方針**　全対象バージョンで、有効な入力は検証を成功させる。別の DOM 文書への出力でも ID 属性として登録し、検証だけの場合は入力を変更しない。イベントリーダーの部分木は開始イベントを 1 回だけ処理し、直後の兄弟要素を残す。[unjw の回帰試験](../tests/compare-xml-validation-extensions.sh) で両方を検査する。

<a id="validation-reset"></a>

## Validator の設定変更後に reset すると初回の検証が失敗する

OpenJDK 8u514、11.0.33.1、17.0.21、21.0.2、25.0.2 で確認した。[再現コード](../tests/fixtures/XmlValidatorResetProbe.java) は引数なしの `SchemaFactory.newSchema()` から作った検証器で `ACCESS_EXTERNAL_SCHEMA` または `FEATURE_SECURE_PROCESSING` を設定し、初回の `validate(StreamSource)` より前に `reset()` を呼ぶ。全版で次の検証が `NullPointerException` になった。OpenJDK 25 では `StreamValidatorHelper.initialize` から `XMLDocumentFragmentScannerImpl.setProperty` に渡ったセキュリティ設定の管理オブジェクトが null だった。設定を変更せずに `reset()` した場合は、同じ入力を検証できた。

unjw は [Validator.reset() の契約](https://docs.oracle.com/en/java/javase/25/docs/api/java.xml/javax/xml/validation/Validator.html#reset()) に従い、検証器を作成した時点の設定へ戻す。上記の例外は再現しない。[設定の比較](../tests/fixtures/XmlValidationSettingsProbe.java) では、セキュア処理を有効から無効に変更してリセットすると OpenJDK 8u514 だけが無効のままだった。unjw は Java 8 設定でも元の値に戻す。[回帰試験](../tests/compare-xml-validator-reset.sh) は外部スキーマの許可・禁止、作成後のファクトリー設定変更、連続リセット、ゲストにディレクトリーを公開しない場合を区別する。

## XSLT 1.0 のテンプレート照合、結果ツリー断片、採番、キー検索

[再現コード](../tests/fixtures/OpenJdkXsltIssues.java) を OpenJDK 8u514、11.0.33.1、17.0.21.1、21.0.2、25.0.2 で実行し、5 版とも次の出力を確認した。上記の再現スクリプトに含まれる。

```text
xslt first=FKLF-LK-
xslt reused=F-L-KL
xslt fresh=F-LFKL
xslt fragment=true:false:false
xslt numbers=(001)Z(026)AA(027)AB
xslt keys=4:123
xslt keys=4:123
xslt keys=3:13
xslt keys=2:13
xslt keys=0:
xslt keys=0:
```

### スタイルシートの xml:space が子の出力要素に引き継がれない

OpenJDK 21.0.2 と 25.0.2 で [XmlLiteralStylesheetProbe](../tests/fixtures/XmlLiteralStylesheetProbe.java) を実行した。`xml:space="preserve"` を指定した `out` の直下の空白は残ったが、指定を上書きしていない子要素 `a` では `xsl:value-of` の前後の空白が消えた。比較用の `b` には明示的に `default` を指定した。

```xml
<out xml:space="preserve">  <a>text</a><b xml:space="default"><c/></b>  </out>
```

OpenJDK 25 の XSLTC の `compiler/Text.java` は直近の親のリテラル結果要素だけを調べている。unjw でもスタイルシート内の空白について同じ扱いにした。入力 XML に適用する `xsl:strip-space` とは別の処理になる。

### 同じ Transformer を再利用すると先頭要素の照合結果が変わる

スタイルシートは各 group 内の最初の i を F、最後を L、指定属性に一致した要素を K、それ以外の i をハイフンで出力する。文書 A を変換した後に同じ Transformer で文書 B を変換すると、B の 2 番目の group の先頭要素が通常の i として処理される。同じ Templates から新しい Transformer を生成して B を変換すると、その要素は F になる。再利用の有無だけで B の結果が異なる。OpenJDK 25 の XSLTC では StepPattern が数値位置述語のイテレーターを変換器に保持する。unjw では親子の文書内位置だけを Transformer ごとに保持する。元の DOM は保持しない。[XSLT 1.0 §5.2](https://www.w3.org/TR/xslt-10/#patterns) では位置述語を対象ノードとその兄弟に対して評価する。

### 空要素を引数として渡すと真偽値が変わる

変数の本文で空要素 `<empty/>` を作成し、同じ値を名前付きテンプレートに渡す。変数を直接 boolean に変換すると true、渡した引数を変換すると false になる。引数の既定値を同じ空要素にした場合も false になる。[XSLT 1.0 §11.1](https://www.w3.org/TR/xslt-10/#section-Result-Tree-Fragments) では、結果ツリー断片に対して許可された演算はルートノードを 1 つ含むノード集合と同様に扱う。文字列値が空でもこの集合は空ではない。unjw では引数として受け取った断片の真偽値を文字列値から求め、copy-of 用に元の構造を保持する。

### 別の xsl:number の明示値が次の兄弟の採番に影響する

同じ親の下の 3 個の i 要素について、各回で `<xsl:number format="(001)"/>` と `<xsl:number value="position()+25" format="A"/>` を順に実行する。兄弟の順番と英字を独立に計算すると `(001)Z(002)AA(003)AB` になる。5 版とも 2 個目と 3 個目に直前の英字に対応する 26 と 27 が出た。Transformer の再利用や並べ替えは不要。OpenJDK 25 の XSLTC は count と from を省略した場合に同じ level の NodeCounter を共有する。setStartNode を呼んでも setValue で指定した値が残る。unjw でも同じ範囲で明示値を保持する。[再現コード](../tests/fixtures/OpenJdkXsltIssues.java) の numbers を参照。

### 外部文書の xsl:number で文書境界を越える

[複数文書の比較コード](../tests/fixtures/XmlDocumentSetProbe.java) は `document(r/src)` で複数の文書を読み、`v` の子の `item` に対して `level="any" count="item"` を実行する。OpenJDK 8u514、11.0.33.1、17.0.21.1、21.0.2、25.0.2 は次の結果になった。

| from の指定 | 結果 |
| --- | --- |
| `v` | 各文書の先頭の item は 1 |
| 省略 | `ArrayIndexOutOfBoundsException` を原因とする `TransformerException` |
| `/` | XSLTC が生成した matchesFrom の検証で `VerifyError` |

OpenJDK 25 の AnyNodeCounter はノード番号を減らしながら from に一致するノードか主文書の先頭まで調べる。from を省略した再現例では SAX2DTM2 の getExpandedTypeID2 で配列境界を越えた。from に存在しない要素名を指定しても同様だった。from にスラッシュを指定した場合は、生成されたメソッドのオペランドスタックが空というエラーになる。unjw は外部文書を採番する際に同じ例外型と原因を再現する。実際に不正なコードを生成したり、配列の範囲外にアクセスしたりする必要はない。

### xsl:key の match に属性を指定しても検索結果が空になる

[比較コード](../tests/fixtures/XmlStylesheetProbe.java) の attrKeys では `@a` を対象に `use="."` を指定した。同じ値の属性が 2 個あっても `count(key('v','2'))` は 0 になる。同名のキーを要素と属性に対して宣言した例では要素だけが返り、OpenJDK 8・11・17・21・25 の出力は `attrkeys=0:j3:3` だった。OpenJDK 25 の XSLTC は索引の構築時に子孫軸をたどるため、属性を照合しない。unjw でもこの挙動を維持する。

### key() の検索結果で count() が反復件数と一致しない

[再現コード](../tests/fixtures/OpenJdkXsltIssues.java) で、属性 v が順に a、b、a の 3 要素に対し、検索値を含むノード集合を `key('k',r/find)` に渡す。検索値が b、a の場合も b、a、b の場合も、xsl:for-each は文書順に 1、2、3 の 3 要素を出力する。同じ式を count() に渡すと、入力に存在する i 要素の総数を超える 4 が返る。上記 5 版で再現した。OpenJDK 25 の KeyIndexIterator は複数回ヒットした場合にヒープを使う。getLast が reset 後に数えると、先頭の初期値も 1 件に含まれる。unjw では直接の count(key(...)) だけにこの差を反映する。反復時は文書順に重複を除いた結果を返す。

<a id="tiff-reduced"></a>

## TIFF で書き込む成分を減らすと読み戻せない

OpenJDK 11・17・21・25 の TIFF ライターで 9×7 の 8 ビット RGB 画像に対し、`ImageWriteParam.setSourceBands` で `[0]` または `[2,0]` を指定すると、`SamplesPerPixel`（277）が 3 のまま残る。`StripByteCounts`（279）は選択後の 63 または 126 バイトになり、同じ JDK で読み込むと `EOFException` が発生する。RGBA から 3 成分に減らす場合も同様。RGB の全成分を `[2,1,0]` と並べ替える場合は 189 バイトを正常に読み戻せる。

OpenJDK 25 では [16 ビット RGB・RGBA の部分画像](../tests/fixtures/ImageTiffWideProbe.java)でも再現した。バンド数を減らした 24 件のうち、非圧縮ストリップの 12 件は再読込時に `EOFException`、間引き付き Deflate タイルの 12 件は画像の寸法またはバンド数が期待値と一致しなかった。バンド数を維持した 16 件は全サンプルが一致した。

unjw は選択後の成分数でタグと画素を出力する。2 成分では RGB の `[2,0]` は青と赤をグレーと補助サンプルとして、RGBA の `[0,3]` は赤とアルファをグレーと透過として保存する。OpenJDK 25 の `TIFFDecompressor` は各 8 ビットの 2 成分をグレーとアルファとして読み込む。補助サンプル（`ExtraSamples=0`）の値が 0 の場合、OpenJDK では透明、unjw では不透明となる。[読戻し試験](../tests/fixtures/ImageTiffBandsProbe.java)では元画像のラスターにある各成分を期待値にする。

<a id="tiff-stream-format"></a>

## TIFF のストリーム形式定義を取得できない

[再現コード](../tests/fixtures/ImageTiffStreamProbe.java)で OpenJDK 11・17・21・25 を確認した。TIFF の `ImageWriter.getDefaultStreamMetadata(null)` が返すオブジェクトは、`getMetadataFormatNames()` に `javax_imageio_tiff_stream_1.0` を列挙する。この名前で `getAsTree` と `mergeTree` を呼ぶと `ByteOrder` を取得・変更できる。

一方、同じ名前の `getMetadataFormat` は `IllegalStateException: Can't obtain format` を送出する。原因は `NullPointerException`。OpenJDK 25 の例外メッセージでは、形式定義のクラスを取得できず、null に対して `Class.getMethod` を呼び出している。バイト順を指定した TIFF の保存と再読み込みは成功する。

## TIFF の標準メタデータ

[再現コード](../tests/fixtures/OpenJdkTiffIssues.java) は `TIFFDirectory` と標準ツリー `javax_imageio_1.0` の変換だけを行う。

### インチ単位の画像位置が実寸の10倍になる

`ResolutionUnit`（296）をインチにして `XPosition`（286）と `YPosition`（287）にそれぞれ分数 1/2 を設定する。実寸は 12.7 mm だが、標準ツリーの `HorizontalPosition` と `VerticalPosition` はともに `127.0` になる。換算係数が 254 になっている。

**unjw の方針は OpenJDK 互換。** [位置の変換処理](../src/wasm/bytecode/desktop/tiff/directory/standard.rs)ではこの係数を維持する。対象は画像の位置情報に限られ、画素寸法や画素値は変わらない。

### NewSubfileType を標準ツリー経由で復元できない

`NewSubfileType`（254）を LONG 型の値 1 として設定すると、標準ツリーに `SubimageInterpretation=ReducedResolution` が出力される。同じツリーを空の TIFF メタデータへ `mergeTree` すると、SHORT 型で復元しようとして次の例外が発生する。

```text
java.lang.IllegalArgumentException: Illegal data type Short for tag "NewSubfileType"
```

unjw は標準ツリーからの復元時にタグ 254 を LONG 型で格納する。対象は ReducedResolution（1）、SinglePage（2）、TransparencyMask（4）。[TiffNodeProbe](../tests/fixtures/TiffNodeProbe.java) で Java 11・17・21・25 設定の各値を標準ツリー経由で復元し、元の LONG 型、要素数 1、値が一致することを確認した。複数のフラグを同時に保持するには TIFF 固有のツリーを使う。

<a id="rendered-origin"></a>

## 部分画像の getData() と独自 RenderedImage の GIF 書き込み

OpenJDK 8u514・11.0.33.1・17.0.21.1・21.0.2・25.0.2 で次の二つの現象を別々に確認した。

1. `TYPE_INT_RGB` の 9×10 画像から `getSubimage(1, 2, 6, 5)` で切り出し、部分画像の左上を白にする。`getRaster()` は 6×5 で先頭の赤成分は 255、引数なしの `getData()` は 9×10 で先頭の赤成分は 0 だった。このラスターをそのまま渡すと書き込み前に寸法と画素が異なる。unjw の `getData()` は部分画像の範囲だけをコピーする。
2. [独自画像の再現コード](../tests/fixtures/ImageRenderedProbe.java) では `getData()` が要求どおりの寸法と原点を持つ独立したラスターを返すようにした。この場合も GIF では、6×5 の白黒模様を原点 (3, -3) に置くと標準画像型 1・5・6・10・13 で `ArrayIndexOutOfBoundsException` が発生した。原点 (-2, 2) の 2 タイル構成では型 1・5・6 で発生した。型 12 はいずれも成功した。各版で `ImageIO.write` と `ImageWriter.write` の両方で再現した。BMP ではラスターを正しく切り出した後に画素の差は観測されなかった。

2 の再現には上記クラスを `javac --release 8` でコンパイルし、引数 `diagnostic png bmp gif wbmp jpeg tiff` を指定する。Java 8 は末尾の `tiff` を省く。unjw では原点と格納位置を補正して画素を維持し、[比較テスト](../tests/compare-image-readers.sh) の `--rendered` では、表示領域を原点ゼロにコピーした画像を参照に使う。

## GIF の局所色表の並び順が再保存で失われる

[再現コード](../tests/fixtures/ImageGifSortProbe.java) では、全体色表を白黒、局所色表を赤と青にした 1×1 の GIF を読み、両方のメタデータを指定して保存する。[GIF89a 第18節・第20節](https://www.w3.org/Graphics/GIF/spec-gif89a.txt) では、並び順を表すビットは全体色表が `0x08`、局所色表が `0x20` である。

OpenJDK 8・11・17・21・25 は局所色表の `sortFlag=TRUE` を画像記述子の予約ビット `0x08` に書く。同じリーダーで読み直すと `FALSE` になる。全体色表のフラグと赤の画素は変わらない。入力の予約ビットだけを立てた場合は並び順の指定として扱われない。

unjw は元の局所色表を出力するときだけ `0x20` を引き継ぎ、予約ビットをゼロにする。比較は `tests/compare-image-readers.sh --gif-sort` で行う。

## GIF のインターレース読み込み

[再現コード](../tests/fixtures/OpenJdkImageIssues.java) はメモリ上で GIF を書き出して読み直す。

### 高さ2〜4の画像で行が欠落する

幅1の各行に青成分で行番号を付け、`ImageIO.write` の既定設定で保存して `ImageIO.read` で読み直す。

| 高さ | 元の行順 | 読み込んだ行順 |
| --- | --- | --- |
| 1 | 1 | 1 |
| 2 | 12 | 11 |
| 3 | 123 | 112 |
| 4 | 1234 | 1421 |
| 5 | 12345 | 12345 |
| 6 | 123456 | 123456 |

[同一ファイルを交換するテスト](../tests/compare-image-gif-rows.sh)（[比較用の画像生成と検査](../tests/fixtures/ImageInterlacedGifProbe.java)）では unjw が元の行順を復元した。unjw は行を保持し、明示的な指定や画像メタデータがない場合に限って高さ2〜4の出力を順次形式にする。これにより OpenJDK での行欠落を避ける。

### 開始パスを1以上にすると出力先が更新されない

高さ16の画像を使い、色番号203で埋めた出力先に `setSourceProgressivePasses(first, 1)` で1パス分を読み込む。入力の色番号は1〜16なので、更新された行を区別できる。

| 開始パス | 0 | 1 | 2 | 3 |
| --- | ---: | ---: | ---: | ---: |
| 各パスの行数 | 2 | 2 | 4 | 8 |
| OpenJDK で更新された行数 | 2 | 0 | 0 | 0 |

unjw は開始パスが1以上の場合に全行を読み込む。指定したパスだけを読む処理と OpenJDK の挙動のどちらを採用するかは確認待ち。

## BMP の部分読み込みとバンド指定

### 既存の白い画素を黒で上書きできない

[再現コード](../tests/fixtures/OpenJdkImageIssues.java)で黒3画素の1ビット BMP を、白5画素の既存画像の位置 (1, 0) に読み込む。上書き後の色番号は `10001` になるはずだが、実際には `11111` のままになる。部分転送時に元の値とのビット OR を取るため、既に立っているビットを消せない。

unjw でも1・4ビットの部分転送でこの挙動を維持する。全行をそのまま読み込む場合は値を置き換える。[非ゼロの既存画像を使う比較](../tests/fixtures/ImageBmpRasterProbe.java)で両者を照合する。

### BMP のパレットとメタデータの色が一致しない

[ImageBmpMetadataProbe.java](../tests/fixtures/ImageBmpMetadataProbe.java) で OpenJDK 21・25 の両方に再現した。2×1 画素の 1 ビット BMP の色表に、予約バイトがどちらも 0 の 2 色を格納する。

| 色番号 | 復号した RGB | BMP 固有ツリーの Red / Green / Blue / Alpha | 標準ツリーの red / green / blue / alpha |
| --- | --- | --- | --- |
| 0 | `#112233` | 51 / 34 / 17 / 0 | 51 / 34 / 17 / 属性なし |
| 1 | `#445566` | 102 / 85 / 68 / 0 | 0 / 102 / 85 / 68 |

BMP 固有ツリーは BGR の格納順に Red、Green、Blue と名前を付ける。さらに標準ツリーは 4 バイト目が 0 の場合に読み取り位置を進めないため、次の色は直前の予約バイトから始まり、末尾の赤成分が透明度として現れる。unjw は同じ 2 色を正しく復号するが、現時点では BMP の `getImageMetadata(0)` は `null` を返す。

### WBMP リーダーの入力を変更した直後に前の寸法が返る

OpenJDK 21・25 で [ImageWbmpMetadataProbe](../tests/fixtures/ImageWbmpMetadataProbe.java) に `direct` を渡して再現。3×2 のメタデータを取得し、`reset()` と `setInput(stream, false, true)` で 129×1 の入力へ切り替える。直後に `getImageMetadata(0)` を呼ぶと、前の 3×2 と同一のオブジェクトが返った。先に `getWidth(0)` を呼べば、新しい 129×1 のメタデータが返る。取得済みの最初のオブジェクトはどちらの場合も 3×2 を保つ。

### BMP のバンド指定に関する注意点

[バンド指定の診断](../tests/fixtures/ImageBmpBandsProbe.java)では、`TYPE_INT_RGB`、`TYPE_INT_BGR`、`TYPE_3BYTE_BGR` の書き込み時に、全成分を元の順序で指定する `setSourceBands(new int[]{0,1,2})` でも `IllegalArgumentException` が発生する。

1・4・8 ビットの独自パレット画像でも、唯一のバンドを `setSourceBands(new int[]{0})` で指定すると OpenJDK 8・11・17・21・25 はすべて `IllegalArgumentException` を返す。バンド指定を省くと同じ部分画像と間引き設定で保存できる。unjw はどちらでも色を保って保存できる。[比較スクリプト](../tests/compare-image-indexed.sh) の `--bmp-band` で各版の結果を並べて確認できる。

また、既存の3成分画像に一部を読み込む際、範囲外のバンド番号 3 を指定すると隣接する画素に影響する場合がある。unjw は全成分を指定した保存を許可する。24 ビット BMP の既存の `TYPE_3BYTE_BGR` への部分読込では、両方のバンド配列が指定されているとき、範囲外の番号を画素転送前に `IllegalArgumentException` で拒否する。

<a id="bmp-repeat"></a>

### OpenJDK 8 で BMP 全体の読込直後に部分読込すると画素がすべて色番号 0 になる

[ImageIndexedProbe](../tests/fixtures/ImageIndexedProbe.java) で、13×7 の非圧縮 BMP を `ImageReader.read(0)` で読み、同じ入力を設定したまま再度 `read(0, param)` を呼ぶ。左上 (1, 1) から 11×5 を指定し、縦横ともに 2 画素おき、間引き開始位置 (1, 0)、転送先 (2, 1) とする。

OpenJDK 8u514 では 1・4・8 ビットの 5 ファイルすべてで、出力画像 7×4 の色番号がすべて 0 になった。リーダーをリセットして新しい入力を設定すると正しく読み込める。OpenJDK 11・17・21・25 では入力を設定し直さなくても同じ画素になる。[比較スクリプト](../tests/compare-image-indexed.sh) に `--repeat` と Java 8 の実行ファイルを渡すと、OpenJDK 8 の同一入力での再読込と新しい入力での結果を比較できる。

unjw は Java 8 設定でも同一入力から正しい色番号を再読込する。通常の比較では新しい入力を設定した OpenJDK 8 の結果を期待値にする。

<a id="bmp-destination"></a>

### 24 ビット BMP の転送先によって例外や色ずれが発生する

**unjw は転送先の画像型に合わせて色を変換する。** 非圧縮の 24 ビット BMP を `ImageReadParam.setDestination` で指定した既存画像に読み込むときは、全体・部分読込ともにこの動作を維持する。部分読込では転送範囲外の画素を保持する。以下の OpenJDK の例外や色ずれは再現しない。

[`tools/low-load bash tests/probe-openjdk-issues.sh`](../tests/probe-openjdk-issues.sh) は[再現コード](../tests/fixtures/ImageBmpDestinationProbe.java)を引数なしで実行し、9×7 の非圧縮 BMP を同じ寸法の既存画像へ読み込む。部分読込では左上 (1, 1) から 4×3 を指定する。次の表はこの条件での OpenJDK の結果で、8・11・17・21・25 で例外の型と画素のハッシュが一致した。

| 転送先 | 全体 | 部分 |
| --- | --- | --- |
| `TYPE_3BYTE_BGR` | 正常 | 正常 |
| `TYPE_INT_RGB` など整数型、565・555 | `NullPointerException` | `ClassCastException` |
| `TYPE_USHORT_GRAY` | `NullPointerException` | `NullPointerException` |
| `TYPE_4BYTE_ABGR`、同 PRE | 3 バイト単位で書き込む | 3 バイト単位で書き込む |
| `TYPE_BYTE_GRAY`、`TYPE_BYTE_INDEXED` | `IndexOutOfBoundsException` | 書き込みが指定領域外に及ぶ |
| `TYPE_BYTE_BINARY` | `IndexOutOfBoundsException` | `ClassCastException` |

[`--bmp-destination` の回帰テスト](../tests/compare-image-readers.sh)では、OpenJDK で通常どおり復号した画素を `BufferedImage.setRGB` で転送した結果（再現コードの `converted`）を期待値とする。標準 13 型への全体・部分読込で、unjw が指定された画像を返すことと、転送範囲外を含む画素のハッシュを確認する。

### OpenJDK 8u514 で圧縮 BMP の復号中に配列の範囲外例外が発生する

[圧縮 BMP の再現コード](../tests/fixtures/ImageBmpRasterProbe.java) の `rle-diagnostic` は、幅37・高さ17の画像を反復列と非圧縮の画素列から構成する。入力の作成に BMP ライターは使わない。非圧縮部分は9画素と8画素の2列で、各列のデータ長が奇数バイトなら1バイトの詰め物を加える。

| 入力 | 8u514 の `ImageIO.read` | 11・17・21・25 |
| --- | --- | --- |
| RLE4、反復列と非圧縮列の混在 | `ArrayIndexOutOfBoundsException: 37` | 復号成功 |
| RLE8、移動命令なし | 復号成功 | 復号成功 |
| RLE8、移動命令 (3, 0) または (3, 2) あり | `ArrayIndexOutOfBoundsException: 629` | 復号成功 |

この差は上記の入力で観測したもの。RLE4・RLE8 のすべてのファイルで起きるわけではない。unjw は Java 8 設定でも 11 以降の正常な復号結果を採用する。反復列だけを使う対照ケースは 8u514 でも成功する。

<a id="jpeg-cmyk-lut-resave"></a>

## CMYK の ICC 変換表を単体で使えるが、JPEG に埋め込むと再保存に失敗する

OpenJDK 21・25 で、Ghostscript の `ps_cmyk.icc`（5,340 バイト）を分割した APP2 として 4 成分 JPEG に格納した。`ICC_Profile.getInstance(byte[])` と `ICC_ColorSpace` による RGB 双方向の変換は成功する。一方、`ImageIO.read` は `JPEGImageReader.setImageData` 内の `ICC_Profile.getData()` でプロファイルの再保存に失敗し、`CMMException`（`LCMS error 13: LUT is not suitable to be saved as LutBToA`）を原因とする `IIOException` を送出した。

[比較試験](../tests/compare-image-jpeg-cmyk-icc.sh)は ICC v4.2 の `mft2` の逆方向に単位行列以外の行列を持つ[合成プロファイル](../tests/fixtures/ImageJpegCmykIccWriter.java)で再現する。逆方向を単位行列に戻した合成画像は OpenJDK でも読めた。実ファイルで比較する場合は `--legacy-profile /usr/share/color/icc/ghostscript/ps_cmyk.icc` を指定する。

unjw は対応する両方向の変換表のサイズ、チャンネル数、格子点数と参照範囲を検査し、再保存せずに元のデータを使う。実ファイルの CMYK 値 `[191, 159, 95, 63]` は、OpenJDK でプロファイルを単体利用した場合と同じ RGB 値 `[0, 101, 168]` になった。

## JPEG のバンド指定

### 2 成分を出力できるが、同じ JDK で読み戻せない

[再現コード](../tests/fixtures/ImageJpegBandsProbe.java) の `two-band-diagnostic` は `TYPE_INT_RGB` の部分画像から緑と青だけを選択する。OpenJDK 8u514・11・17・21・25 で `ImageWriter.write` は成功し、出力したバイト列を同じ JDK の `ImageIO.read` に渡すと `javax.imageio.IIOException` が発生した。unjw は現在、書込時に失敗する。

### RGB565 の緑が 5 ビットに収まらない場合に結果が変動する

OpenJDK 25 で上記コードの `encode(BufferedImage.TYPE_USHORT_565_RGB, new int[]{1, 2, 0})` に相当する入力を調査した。緑のサンプル値 32 を先頭の 5 ビットの位置に移すと、同じ入力でも復号後の赤が 46 と 116 に変動した。通常の比較と再現スクリプトではこの組み合わせを実行しない。緑が 0・1・15・23・31 の場合には全 6 順列を比較している。

## HijrahChronology の上限直後の 1 月

[HijrahCalendarProbe](../tests/fixtures/HijrahCalendarProbe.java) で OpenJDK 8・11・17・21・25 の `HijrahChronology.INSTANCE` を比較した。対応年は 1300～1600 年だが、`date(1601, 1, 1)` と `dateYearDay(1601, 1)` では、下限外の年で送出される `DateTimeException` と異なり `ArrayIndexOutOfBoundsException` が発生する。メッセージは 8 が `3613`、11 以降が `Index 3613 out of bounds for length 3613`。unjw は表の境界を越えて読み出すことなく、対象版の例外を生成する。

また、有効な日付 `HijrahDate.of(1445, 9, 1)` に対して `with(ChronoField.ERA, 1)` を呼ぶと、全 5 版で現在の元号 AH を指定しているにもかかわらず、年を -1444 とした `DateTimeException` が発生した。再現と比較には `bash tests/compare-runtime.sh --hijrah-calendar` を使う。

<a id="week-date-8"></a>

## OpenJDK 8 で区切りなしの週日付を読み戻せない

[CalendarWeekProbe](../tests/fixtures/CalendarWeekProbe.java) で `DateTimeFormatter.ofPattern("YYYYwwe", Locale.UK)` を使うと、2021 年 1 月 1 日は OpenJDK 8・11・17・21・25 のすべてで `2020535` になる。同じ書式で `LocalDate.parse("2020535", formatter)` を呼ぶと、8 は位置 0 で `DateTimeParseException` を送出し、11 以降の比較対象では元の日付に戻る。区切りを入れた `YYYY-'W'ww-e` では 8 でも読み戻せる。unjw は対象版に合わせる。比較には `bash tests/compare-runtime.sh --calendar-week` を使う。

<a id="null-calendar-type"></a>

## 独自の暦で種類が未定義だと文字による日付解析に失敗する

`Chronology.getCalendarType()` は対応する Unicode 暦種別がないときに `null` を返せる。[OpenJdkNullCalendarType](../tests/fixtures/OpenJdkNullCalendarType.java) と [ChronologyDefaultsProbe](../tests/fixtures/ChronologyDefaultsProbe.java) を組み合わせ、米国英語の `DateTimeFormatter.withChronology` で確認した。OpenJDK 8・11・17・21・25 のいずれも数値の月（`MM` の `02`）は解析できたが、`EEE` の `Mon`、`MMM` の `Feb`、`G` の `AD`、`a` の `AM` は `NullPointerException` を原因とする `DateTimeParseException` になった。原因例外には 8・11 ではメッセージが付かない。17 では `<parameter1>`、21・25 では `requestID` への参照を示す。unjw の文字による解析は全版で 21 以降と同じく `requestID` を示す原因例外を返す。数値だけの解析と書式化時の版別の動作は維持する。`bash tests/compare-runtime.sh --provider-parse` で比較する。

<a id="keytab-hole"></a>
## KeyTab の大きな削除済み領域

[KerberosKeyTabProbe](../tests/fixtures/KerberosKeyTabProbe.java) の `hole` は形式 0x0502 のファイルで、正常な鍵の間に長さ −33,000 とゼロ 33,000 バイトの削除済み領域を挿入する。OpenJDK 8u514 では `exists()` は真だが `getKeys()` は空だった。11・17・21・25 では対象の4件が版番号 300、300、4、1 の順で返った。Java 8 設定の unjw も新しい版に合わせてこの領域を読み飛ばす。[比較スクリプト](../tests/compare-keytab.sh) はこの入力だけ Java 8 の比較先をビルド用 JDK に切り替える。

## OpenJDK 8・11 で Matcher が検索領域の終端を越える

[再現コード](../tests/fixtures/RegexRegionPairProbe.java) で `猫猫😀` に対して `region(1, 3)` を指定すると、絵文字の上位サロゲートだけが領域に入る。`((?:猫|猫猫)+)(😀|x)` を検索したとき、8u514 と 11.0.33.1 は `regionEnd() == 3` にもかかわらず `find()` が成功して `end() == 4` となる。17.0.21.1、21.0.2、25.0.2 は一致しない。unjw は全設定で領域内の UTF-16 コード単位だけを照合し、後者に合わせる。

<a id="tomcat-jsp-attribute-namespace"></a>
## Tomcat の互換性メモ — JSPX の名前付き属性で名前空間が失われる

Tomcat 11.0.27 では、`xmlns:b="urn:second"` の下で動的属性を [直接指定](../tests/fixtures/scriptDynamic.jspx)すると URI は `urn:second` になる。[本文指定](../tests/fixtures/scriptNamedNamespace.jspx)の `<jsp:attribute name="b:body">named</jsp:attribute>` では URI が `null` になる。どちらもローカル名は `body`、値は `named` だった。

[Jakarta Pages 4.0 の jsp:attribute](https://jakarta.ee/specifications/pages/4.0/jakarta-server-pages-spec-4.0) は QName を認めている。[DynamicAttributes.setDynamicAttribute](https://jakarta.ee/specifications/pages/4.0/apidocs/jakarta.servlet.jsp/jakarta/servlet/jsp/tagext/DynamicAttributes.html) に従い、unjw では両方とも接頭辞から解決した URI を渡す。`tests/compare-servlet.sh --jsp-script` で unjw の URI が欠落した場合は失敗とする。

<a id="tomcat-jsp-param"></a>

<a id="tomcat-script-free-alias"></a>

<a id="tomcat-missing-resource"></a>

## Tomcat の互換性メモ — 未設定の環境値と未解決の参照

[独立した三つの WAR](../tests/compare-servlet-unresolved.sh) で組み込み Tomcat 9.0.118・11.0.27 を比較した。String の setter に名前だけを指定した `@Resource` と、存在しない環境値を lookup で指定した場合は、いずれも初回アクセス時に NameNotFoundException で HTTP 500 となった。unjw は前者で [Jakarta EE 11 第 5.4 節](https://jakarta.ee/specifications/platform/11/jakarta-platform-spec-11.0) に従い初期値を維持する。後者は HTTP 500 となる。

未設定の DataSource でも両者が HTTP 500 となった。比較用の Tomcat では DBCP の BasicDataSourceFactory がクラスパスに存在しないため NamingException が発生した。DBCP 同梱時の動作はこの試験の対象外。unjw では設定された接続先がないため注入に失敗する。

<a id="tomcat-resource-lookup"></a>

## Tomcat の互換性メモ — 親クラスに指定した文字列の別名

Tomcat 11.0.27 で、`web.xml` に文字列の環境値 `title` を定義し、Servlet の親クラスの String フィールドに `@Resource(name="otherTitle", lookup="java:comp/env/title")` を指定した。Servlet の生成時に `otherTitle` の検索で `NameNotFoundException` が発生し、HTTP 500 になった。unjw は [別名の試験](../tests/fixtures/ServletResourceAlias.java) のとおり、同じ WAR 内の `title` を解決して注入する。

## Tomcat の互換性メモ — JSPX の接頭辞で ScriptFreeTLV の検査結果が変わる

[翻訳比較](../tests/compare-jsp-tlv.py)で Tomcat 11.0.27 の JspC と JSTL API 3.0.2 を使用した。`jsp` と `j` をともに `http://java.sun.com/JSP/Page` に束縛すると、式を禁止したページで `jsp:expression` は拒否されるが `j:expression` は受理される。禁止した `j:scriptlet` と `j:declaration` も受理された。これは JSP と JSTL の組み合わせでの観測で、OpenJDK 単体の問題ではない。

[Jakarta Pages 4.0](https://jakarta.ee/specifications/pages/4.0/jakarta-server-pages-spec-4.0) は JSP 文書の要素を名前空間 URI で識別する。unjw の事前変換はどちらの接頭辞にも同じ禁止設定を適用する。`allowExpressions=true` の場合は両処理系とも `j:expression` を許可する。

<a id="tomcat-mapping-record"></a>

## Tomcat の互換性メモ — JSP からリクエストのマッピングを参照すると例外になる

Tomcat 11.0.27 と OpenJDK 25 で、`pageContext.request.httpServletMapping` を変数 `mapping` に保存し、`${not empty mapping.pattern}` を評価すると HTTP 500 になった。`jakarta.el.RecordELResolver` が非公開の `org.apache.catalina.core.ApplicationMapping$MappingImpl` のメンバーを呼び出す際に `IllegalAccessException` が発生した。

unjw は公開インターフェイス `HttpServletMapping` の getter を呼び出す。[比較スクリプト](../tests/fixtures/compare_servlet.py) は [検査ページ](../tests/fixtures/mappingGetters.jsp) を unjw だけに要求し、`pattern` と `servletName` が空でなく、`matchValue` と `mappingMatch` が null でないことを確認する。

## Tomcat の互換性メモ — jsp:attribute で渡した jsp:param の値が分割される

Tomcat 11.0.27 の Jasper は、`jsp:param` の通常の `value` 属性を URL エンコードする一方、`jsp:attribute` の本文で指定した値をそのままクエリーに連結した。次の JSP では、取り込み先の `result.jsp` で `request.getParameter("x")` と `request.getParameter("b")` を確認できる。元のリクエストに同名のパラメーターは含めない。

```jsp
<jsp:include page="/result.jsp">
  <jsp:param name="x"><jsp:attribute name="value">a&b=c</jsp:attribute></jsp:param>
</jsp:include>
```

| 指定方法 | Tomcat 11.0.27 の追加分 | 取り込み先の値 |
| --- | --- | --- |
| `<jsp:param name="x" value="a&b=c"/>` | `x=a%26b%3Dc` | `x` は `a&b=c`、`b` は `null` |
| 上記の本文形式 | `x=a&b=c` | `x` は `a`、`b` は `c` |

[Jakarta Server Pages 4.0 第5.6節・第5.7節](https://jakarta.ee/specifications/pages/4.0/jakarta-server-pages-spec-4.0)では、パラメーターを転送先の URL に追加する場合、リクエストの文字エンコーディングを使い、名前と値の両方を `application/x-www-form-urlencoded` 形式にするよう定めている。`jsp:attribute` は属性値を指定する別の書式で、この規則の例外にはならない。unjw は両形式とも `a&b=c` を一つの値として渡す。Tomcat 側の不具合認定や修正状況は未確認。

## Tomcat の互換性メモ — 列挙定数と文字列の大小比較

[比較用 Servlet](../tests/fixtures/ServletComparisonProbe.java) の `first` は、定数名が `ZETA`、`toString()` が `display` の列挙定数。Tomcat EL 11.0.27 の `ELProcessor` は `first lt 'ZZZ'` で `ELException` を送出した。[Jakarta EL 6.0 第 1.9.1 節と第 1.25.2 節](https://jakarta.ee/specifications/expression-language/6.0/jakarta-expression-language-spec-6.0) に従い、unjw は `name()` で文字列に変換し、辞書順で比較して `true` を返す。[テスト](../tests/compare-jsp-comparison.sh) では左右を入れ替えた `'ZZZ' gt first` も確認する。等値判定では列挙型への変換が優先され、存在しない名前はエラーになる。

## Tomcat の互換性メモ — jsp:element の属性式で加算が文字列連結になる

Tomcat 11.0.27 で、Jasper が生成する Java ソースを確認した。次の例では属性式の周りに括弧がなく、開始タグを作る文字列に `first` と `second` が順に連結される。

```jsp
<% int first = 10; int second = 2; %>
<jsp:element name="div" total="<%= first + second %>"/>
```

| 直接指定した属性式 | Tomcat 11.0.27 | unjw のコア Wasm と WASI HTTP |
|---|---|---|
| `first + second` | `total="102"` | `total="12"` |
| さらに `difference="<%= first - second %>"` を追加 | String と int の減算としてコンパイルエラー | `total="12" difference="8"` |

[Jakarta Server Pages 4.0 第1.14.1節と第5.11節](https://jakarta.ee/specifications/pages/4.0/jakarta-server-pages-spec-4.0) は実行時属性値を式の値として扱う。一方、`jsp:element` で直接指定する標準属性は `name` で、出力要素の属性を表す標準の形式は `jsp:attribute`。現在の [unjw の変換処理](../src/wasm/http/servlet/descriptor/pages/scripting/element.rs) は Java 式を括弧で囲んでから連結する。

## Tomcat の互換性メモ — WebSocket のテキスト受信で注釈のバイト上限を超えられる

Java 25 と Tomcat 11.0.27 で `@OnMessage(maxMessageSize = 7)` を指定し、接続時にテキストバッファーを 1,024 に拡大した。[比較用クライアント](../tests/fixtures/WebSocketClientProbe.java) の ByteLimit に 2 フレームで送ると、7 バイトの `😀あ` と 8 バイトの `😀あx` の両方にテキストの返信があった。unjw では [Jakarta WebSocket 2.2 第 4.7.1 節](https://jakarta.ee/specifications/websocket/2.2/jakarta-websocket-spec-2.2) に従い、後者は受信メソッドを呼ばず 1009 で閉じた。

## Tomcat の互換性メモ — WebSocket の onOpen で自分の Session が一覧にない

Java 25・Tomcat 11.0.27 でクライアントの `onOpen` に渡された Session は `getOpenSessions().contains(session)` が false になった。unjw は [Jakarta WebSocket 2.2 の Session](https://jakarta.ee/specifications/websocket/2.2/apidocs/client/jakarta/websocket/session#getOpenSessions()) に従い、開いている自分自身を一覧に含める。[比較試験](../tests/fixtures/WebSocketClientProbe.java) は通知中の値を記録し、unjw で true を要求する。

## Tomcat の互換性メモ — WebSocket の独自型を受け取るハンドラーを解除できない

Java 25・Tomcat 11.0.27 で [複合ハンドラー](../tests/fixtures/WebSocketCodecProbe.java) を登録した。独自型の `Whole<Words>` と `Partial<byte[]>` を兼ねる場合、`getMessageHandlers()` には Tomcat 内部の `PojoMessageHandlerWholeText` だけが入り、元のオブジェクトで `removeMessageHandler` を呼ぶと `IllegalStateException` になった。unjw は登録されたオブジェクトを保持し、同じオブジェクトで両方を解除する。比較用の試験ではこの操作を unjw 側だけで確認する。

## Tomcat の互換性メモ — WebSocket の Reader でも注釈のサイズ上限が適用される

Tomcat 11.0.27 と Java 25 で `@OnMessage(maxMessageSize = 1)` を指定した Reader に `aあ` を分割送信すると、返信の代わりに切断フレームを受信した。上限指定を外すと同じ文字列が返った。[OnMessage の仕様](https://jakarta.ee/specifications/websocket/2.2/apidocs/client/jakarta/websocket/onmessage) に従い、unjw は Reader・InputStream でこの属性を無視する。[比較試験](../tests/fixtures/WebSocketClientProbe.java) は参照側で Streams、unjw 側で上限を指定した LimitedStreams を使用する。

## Tomcat の互換性メモ — WebSocket の Writer で絵文字がバッファー境界をまたぐ

Tomcat 11.0.27 と Java 25 で、`getSendWriter()` に ASCII 8,191 文字、続けて絵文字 1 文字を書き込むと、上位サロゲートで内部バッファーが埋まり、`IllegalArgumentException: Encoding error [MALFORMED[1]]` が発生した。[比較試験](../tests/fixtures/WebSocketClientProbe.java) は参照側だけ絵文字の直前で flush する。unjw は上位サロゲートを持ち越し、事前の flush を省いても同じメッセージを送信できた。

## Tomcat の互換性メモ — JSPX の tagdependent 本文で XML 属性だけ EL が評価される

Tomcat 11.0.27 の JspC が生成した Java ソースで確認した。`t:run` は [TLD](../tests/fixtures/scriptRaw.tld) で `body-content` に `tagdependent` を指定したタグ。

```xml
<t:run mode="direct">${param.q}<item key="${param.q}"/></t:run>
```

JSPX では本文の `${param.q}` は文字列として出力される。一方、`item` の `key` 属性には `PageContextImpl.proprietaryEvaluate` の呼び出しが生成される。本文中の `jsp:expression` は開始タグと終了タグを含めて文字列になる。これは Jasper の翻訳結果に関する観測で、OpenJDK 単体の問題ではない。[Jakarta Server Pages 4.0 第2.2節](https://jakarta.ee/specifications/pages/4.0/jakarta-server-pages-spec-4.0) は `tagdependent` の本文を EL 評価の対象から除外している。第6.3.9節と第6.3.10節では XML テンプレートの要素と属性もテンプレートコンテンツとして説明している。unjw では本文中の XML 属性にも第2.2節の例外を適用し、式を文字列のまま渡す。[比較用 JSPX](../tests/fixtures/scriptRaw.jspx) は同じ式をタグの外にも置き、本文外での評価を確認する。

<a id="rowset-composite-key"></a>

## CachedRowSet の挿入前の主キー検査で列名と Java クラス名を比較する

OpenJDK 25 の `CachedRowSetWriter.insertNewRow` は検索結果の先頭行を調べる。`isPKNameValid` は主キー列名と `getColumnClassName` の戻り値を比較するため、通常の列名では事前検査が働かない。また判定対象になっても複合主キー全体の一致を調べていない。

[再現用クラス](../tests/fixtures/RowSetCompositeKeyProbe.java) を H2 2.5.252 で実行した。OpenJDK 17・21・25 では列 A、B に対し、一方だけの一致による誤拒否は再現しなかった。既存行と同じ組のみが拒否された。unjw はこの事前照会を省略し、挿入時の一意性をデータベースに判定させる。

OpenJDK 21・25 と H2 2.5.252・HSQLDB 2.7.4 の 4 通りで、重複した組の挿入失敗後に `SyncResolver` を調べた。状態は `INSERT_ROW_CONFLICT` で、主キー 2 列の `getConflictValue` は列番号でも列名でも `null`、`setResolvedValue` は `SQLException` となる。unjw でもこの結果を採用し、既存行の値を推測しない。

<a id="rowset-empty-resolver"></a>

## OpenJDK 8・11 で空の SyncResolver の参照が NullPointerException になる

[再現用クラス](../tests/fixtures/RowSetResolverProbe.java) は引数なしで生成した `SyncProviderException` から `getSyncResolver()` を取得する。競合がない状態で `getStatus()`、`getConflictValue(1)`、`getConflictValue("ID")` を呼ぶと、OpenJDK 8・11 ではいずれも `NullPointerException` になった。

OpenJDK 17・21・25 では `getStatus()` が `NO_ROW_CONFLICT`（3）を返し、列番号・列名による値の取得はどちらも `SQLException` になる。unjw は全版でこの挙動に統一する。[比較試験](../tests/compare-rowset-resolver.sh) は 8・11 の参照出力の該当 3 箇所だけを補正する。

## RowSet の競合解決時に更新件数を検査しない

OpenJDK 25 の `CachedRowSetWriter.updateResolvedConflictToDB` は、競合解決時にキーで更新し、`executeUpdate()` の戻り値を検査しない。解決を待つ間に同じキーの値が変わると上書きし得る。行が消えても 0 件の更新を検出できず、一意でないキーでは複数行を更新し得る。

unjw の[解決処理](../src/wasm/bytecode/rowset/connection/writer/resolve.rs)は検索時の全列を条件に含め、1 件だけの更新を要求する。[JDBC 試験](../tests/fixtures/RowSetJdbcHost.java)では別接続での変更と行の複製を扱う。[トランザクションの扱い](COMPATIBILITY.md#disconnected-row-sets)。

<a id="rowset-partial-key"></a>

## CachedRowSet.setKeyColumns が無効な列番号を拒否した後に不完全なキーを返す

OpenJDK 8・11・17・21・25 で、列数 3、設定済みキー `[3, 1]` のときに `setKeyColumns(new int[]{1, 4})` を呼ぶと、`SQLException` の後に `getKeyColumns()` が `[1, 0]` を返した。[API の列番号の条件](https://docs.oracle.com/en/java/javase/25/docs/api/java.sql.rowset/javax/sql/rowset/CachedRowSet.html#setKeyColumns(int%5B%5D))を満たさない 0 が残る。配列の長さが列数を超える場合は変更前のキーが残る。

[再現用クラス](../tests/fixtures/RowSetKeysProbe.java) に引数 `invalid` を渡すと、例外の種類と直後の配列を表示する。OpenJDK 25 の実装では、長さを検査してから新しい配列をフィールドに設定し、各列番号を検査しながらコピーするため、失敗した位置以降は初期値のまま残る。

unjw は全対象版で列番号の検査を完了してから配列を更新し、例外時は元のキーを保持する。

<a id="rowset-insert-delete"></a>

## 隠しクラスで生成したラムダを呼び出すと NoClassDefFoundError になる

[再現コード](../tests/fixtures/DefinedCallbackArrayProbe.java)を `javac --release 17` でコンパイルし、`Body.class` 相当のファイルをクラスパスから外して `callback-body.bin` として読み込む。`Lookup.defineHiddenClass` で定義したクラスからラムダを受け取ると、OpenJDK 17.0.21.1 と 21.0.2 は `instanceof` に成功するが、最初の `Step.advance` 呼び出しで隠しクラス名を含む `NoClassDefFoundError` を送出した。原因は `ClassNotFoundException` だった。

OpenJDK 25.0.2 は同じバイトコードで呼び出しに成功する。unjw では Java 17・21 設定でもこの成功を期待し、[比較スクリプト](../tests/compare-defined-lookup.sh)ではこの試験だけ参照用の Java 25 を `UNJW_REFERENCE_JAVA_25`（既定は PATH 上の `java`）で指定できる。

## CachedRowSet の挿入行で deleteRow が ClassCastException を送出する

OpenJDK 21 で既存行から `moveToInsertRow()` に移り、`deleteRow()` を呼ぶと、内部の `InsertRow` を `Row` に変換しようとして `ClassCastException` が発生した。unjw は [JDBC の deleteRow](https://docs.oracle.com/en/java/javase/25/docs/api/java.sql/java/sql/ResultSet.html#deleteRow()) に従い、既存の行を変更せず `SQLException` を送出する。[比較試験](../tests/compare-rowset-cancel.sh)は、この呼び出しに限り参照 JVM の例外名を補正し、unjw では `SQLException` を要求する。

<a id="rowset-cancel-timing"></a>

## CachedRowSet.cancelRowUpdates が updateRow の後だけ変更を取り消す

[JDBC の cancelRowUpdates](https://docs.oracle.com/en/java/javase/25/docs/api/java.sql/java/sql/ResultSet.html#cancelRowUpdates()) は、`updateRow()` より前の変更を取り消し、呼び出し後は変更しないと定める。

[再現用クラス](../tests/fixtures/RowSetCancelProbe.java) に `timing` を渡すと、OpenJDK 8・11・17・21・25 のすべてで、初期値 10 を 20 に変更して取り消した直後も 20 が残り、列は更新済みだった。続いて 30 を設定し、`updateRow()` の後で取り消すと 10 に戻り、行と列の更新フラグが消えた。OpenJDK 25 の `CachedRowSetImpl` は行の更新フラグが立っているときだけ取り消す。

<a id="png-incompatible-trns"></a>

## PNG の透過色と出力先の色種別が合わないと再読込できない

OpenJDK 8・11・17・21・25 で、グレーまたは RGB の透過色（`tRNS`）がある PNG から `getImageMetadata(0)` を取得し、別の `TYPE_INT_ARGB` 画像とともに `IIOImage` に渡して PNG に保存した。RGB の透過色を `TYPE_BYTE_GRAY` に渡した場合も同様に、書き込みは成功するが、長さが `ff ff ff ff` の `tRNS` ヘッダーの直後に `IDAT` が続く。保存結果を同じ JDK の `ImageIO.read` に渡すと `IIOException: Error skipping PNG metadata` になった。

OpenJDK 25 の `PNGImageWriter.write_tRNS` は色種別を確認する前にチャンクの書き込みを始め、不一致の場合に長さと CRC を確定せずに戻る。グレーの透過色を RGB 画像に渡す場合は 3 成分に同じ値を使用するため、この問題は発生しない。

unjw は出力先の色種別に合わない透過色だけを省略し、画像自体のアルファ値を保持する。[再現用クラス](../tests/fixtures/ImagePngMetadataProbe.java) を引数 `incompatible` で実行すると、不正なチャンク長や不適合な `tRNS` がないことを確認し、再読込後の画素とアルファの有無を検査する。

<a id="png-incompatible-sbit"></a>

## PNG の有効ビット数を別の色形式へ引き継ぐと再読込できない

OpenJDK 21・25 で [ImagePngTextProbe](../tests/fixtures/ImagePngTextProbe.java) のグレー（ケース 20）、パレット（24）、RGBA（27）のメタデータを、2×1 の `TYPE_INT_RGB` 画像と一緒に `IIOImage` に渡して保存した。`sBIT` の長さが `ff ff ff ff` になり、同じ JDK の `ImageIO.read` で `IIOException` になった。OpenJDK 25 の `PNGImageWriter.write_sBIT` は色形式の確認前にチャンクを書き始め、不一致の場合は警告して長さと CRC を確定せずに戻る。

8 ビット RGB（22）からの引き継ぎは成功した。16 ビット RGB（23）から 8 ビット RGB に変えると、再読込はできるが、元の 16・15・14 ビットという値が出力先のビット深度を超える。

<a id="png-background-index"></a>

## PNG の透明色を並べ替えると背景色が変わる

OpenJDK 21・25 で [ImagePngTextProbe](../tests/fixtures/ImagePngTextProbe.java) に `background` を指定し、末尾の透明色ありの画像で確認した。入力の色表は 0 番が不透明な RGB(0, 1, 2)、1 番が透明な RGB(3, 4, 5) で、背景色（`bKGD`）は 1 番を指定する。`ImageReader.getImageMetadata(0)` を同じ画像と一緒に `IIOImage` に渡して保存すると、透明色が 0 番に移動する。背景色の番号は 1 のまま残り、再読込後は RGB(0, 1, 2) を指す。直前の透明色のない画像では元の背景色が保持された。

<a id="png-text-limit"></a>

## PNG の圧縮テキストの展開上限が JDK の更新版によって異なる

[比較用画像](../tests/fixtures/ImagePngTextProbe.java) に、展開するとそれぞれ 262,145 バイトになる ASCII 本文を `zTXt` と圧縮 `iTXt` で格納した。比較した OpenJDK 8・11・17・25 では読み込み時も再保存後も各 262,144 文字、21.0.2+13 では各 262,145 文字になった。21 系の全更新版に共通する差とは限らない。

unjw は Java 21 設定を含め、全版で圧縮本文 1 件につき展開後 256 KiB までを使用する。比較スクリプトの `--png-text` では、Java 21 の参照 JVM だけに `limit-reference` を渡してこの差を補正する。unjw の出力には補正を行わない。テストクラスを引数なしで直接実行すると各 JVM の実際の長さとハッシュ値を確認できる。

<a id="ffm-capture-state"></a>
## FFM で取得対象を指定しない場合の JVM 異常終了と、読み取り専用領域への書き込み

Linux x86-64 の OpenJDK 25.0.2+10 で、整数を 1 個受けて整数を返す C 関数に対して `Linker.Option.captureCallState("errno")` を指定した。呼び出し状態の保存先にアリーナで確保した領域の `asReadOnly()` を渡すと、呼び出しは成功し、保存先の整数が 1 から 37 に変化した。`critical(true)` を併用しても同じだった。通常のヒープ配列は単独指定で拒否され、`critical(true)` 併用時は受け付けられた。

続けて取得名を一つも指定せず `captureCallState()` を渡すと、ハンドルの型を表示する前に HotSpot の内部エラーでプロセスが終了した。Java 例外としては捕捉できなかった。単独での再現性や他の JDK 版は未確認。通常の自動比較にはこの異常終了ケースを含めない。

unjw は空の取得指定をハンドル作成時に、読み取り専用の保存先を外部関数の実行前に、それぞれ `IllegalArgumentException` で拒否する。[専用の試験](../tests/fixtures/NativeCallsProbe.java)は unjw 側だけでこの 2 件を実行し、C 側の値が変化しないことも確認する。

<a id="fork-join-saturation"></a>

## OpenJDK 11 の ForkJoinPool が補充ワーカーの上限で待ち続ける

Linux 版 OpenJDK 11.0.33.1 で、並列度、コア数、最大スレッド数、最低実行可能数をすべて 1、飽和時の判定関数を null とした。唯一のワーカーから次の処理を実行すると、1 秒後もワーカーは RUNNABLE で、`ForkJoinPool.tryCompensate` から `Thread.yield` を呼んでいた。別の比較でも 6 秒以内に終了しなかった。

```java
ForkJoinPool.managedBlock(new ForkJoinPool.ManagedBlocker() {
    public boolean isReleasable() { return false; }
    public boolean block() { return true; }
});
```

OpenJDK 17・21・25 は `block()` を呼ぶ前に `RejectedExecutionException` を送出した。unjw は Java 11 設定でもこの例外を返す方針とする。[比較試験](../tests/fixtures/ForkCompensationProbe.java)では Java 11 の参照実装が停止する組み合わせを除外し、ローカルタスクの取得、待機の許可、補充に余裕のある場合を比較する。
