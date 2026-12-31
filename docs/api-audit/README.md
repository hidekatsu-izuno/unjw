# JDK 25・Jakarta API とテストの照合

2026-12-31 の調査。対象は [互換性表](../COMPATIBILITY.md) の Java SE と Jakarta から始めると絞り込みやすい。[検索画面](index.html) はローカルで開ける。検索欄には `String.valueOf ([CII)` のようにクラス名、メソッド名、JVM 記述子を空白で区切って入力できる。[全件と根拠の ZIP](api-audit.zip) は UTF-8 のタブ区切り。[種別集計](totals.tsv) と [パッケージ集計](packages.tsv) も参照できる。

**主対象 42,413 宣言のうち 16,140 件（38.1%）で直接使用を確認できなかった。** うち 15,374 件はこの調査で参照を検出できず、766 件は間接的な手掛かりだけだった。これはテスト追加候補を探すための静的調査で、実行時カバレッジや不具合数を表さない。型とそのメンバーは別々の宣言として数える。

| 範囲 | 種別 | 全宣言 | 直接使用なし | 使用のみ | 検証候補 1 単位 | 検証候補 複数単位 |
|---|---|---:|---:|---:|---:|---:|
| Java SE | class | 3,125 | 719 | 416 | 796 | 1,194 |
| Java SE | field | 5,438 | 3,694 | 760 | 580 | 404 |
| Java SE | method | 27,605 | 8,932 | 7,032 | 6,320 | 5,321 |
| Jakarta | class | 905 | 322 | 147 | 250 | 186 |
| Jakarta | field | 543 | 365 | 101 | 55 | 22 |
| Jakarta | method | 4,797 | 2,108 | 1,199 | 1,045 | 445 |
| 合計 | | 42,413 | 16,140 | 9,655 | 9,046 | 7,572 |

## 追加を優先したいケース

利用頻度、境界条件、単独で再現できるかを基準に選んだ。ID は今回の apis.tsv に対応する。実際に追加する前に、同じ動作を別の型やヘルパー経由で検証していないか確認する。

| 優先 | API と ID | 確認する動作 |
|---|---|---|
| 高 | String.valueOf(char[], int, int) 3001、copyValueOf(char[]) 3003 | 空区間、末尾、負の長さ、範囲外、生成後の元配列変更を比較する。 |
| 高 | JsonObject.getBoolean(String) 60567、getJsonString 60574、isNull 60578 | キー欠落、JSON null、型違い、正常値で戻り値と例外型を区別する。 |
| 高 | HttpSession.getAccessor 61866、HttpSession.Accessor.access 61885 | セッション継続時と無効化後のコールバック実行有無、属性の可視性、例外を参照実装と比較する。 |
| 高 | Executors.newScheduledThreadPool(int, ThreadFactory) 15862 | 指定したファクトリの使用、遅延タスクのキャンセル、終了後の投入、負のサイズを確認する。 |
| 中 | Response.accepted() と accepted(Object) 64789–64790 | 202 応答で本文の有無、ビルダーの再利用、構築後の状態を比較する。 |
| 中 | LocalDate.adjustInto(Temporal) 11407 | うるう日を LocalDateTime に適用したときの時刻保持、日付を持たない型の例外を確認する。 |
| 中 | FormattableFlags 13691–13693 | Formattable に渡る左寄せ、大文字、代替形式のビットを単独と組合せで確認する。 |

メソッドの直接使用が見つからない件数は java.sql が 855/1,055、java.lang が 445/1,538、java.util が 332/2,108。Jakarta では jakarta.ws.rs.client が 172/261、jakarta.ws.rs.core が 151/452、jakarta.servlet が 119/378。JDBC のドライバ依存機能や CDI の範囲は互換性表の実行制約を併せて確認する。特に CDI は表が全 API を含み、実装の目標は CDI Lite である。

## 判定の読み方

- `none` は宣言に対応する参照を検出できなかったもの。`indirect` は型名、ヘルパー、コンパイラ入力、参照環境だけのテストなどに限られるもの。両者を「直接使用なし」とした。
- `use` は直接の呼び出し、コンストラクタ、メソッド参照、フィールド参照があっても、その式の周囲に検証の手掛かりを検出できなかったもの。型の判定にはその型が宣言したメンバーの使用を集約した。型名だけの言及、import は直接使用に含めない。
- `single` と `multiple` は検証候補が 1 単位、または複数単位。JUnit は実行クラス名とメソッド名の組、tests は元ファイル単位。パラメータの違いで水増ししない。assert 系の引数、throw や fail を含む if の条件、出力や format の引数を候補とした。出力の比較実施や全分岐の通過は保証しない。
- 例えば [CookieTest.java](../../java/jakartaeetcl/src/test/java/jetck/CookieTest.java#L55) は setMaxAge(-1) の後に getter と属性を検証する。setter 自身は別の文なので `use` になる。状態変更系では後続の文も確認する。定数のインライン化、注釈、継承、リフレクション、コールバック、動的生成、間接呼び出しも見落とし得る。
- JDK は OpenJDK 25.0.2 の全システムモジュールの無条件 export から 4,992 型、8,464 フィールド、45,403 メソッドを収録。公開または protected で外側も可視の宣言を採用し、synthetic、bridge は除外した。コンストラクタは method の `<init>`。宣言元、種別、名前、JVM 記述子で照合した。java-se 以外は other-jdk と preview で検索できる。declaration は出力された仮想クラスとの宣言一致であり、動作保証やオプション機能の有無を示さない。
- Jakarta は unjw の仮想クラスを同じ可視性で列挙し、互換性表の 16 JAR と一致した 6,245 宣言を jakarta とした。追加 API、旧仕様、実装用の型など 917 宣言は jakarta-extra に分離した。全範囲を合わせた一覧は 66,021 宣言。

## 根拠と制約

- unjw で成功した OpenJDK 37,293 件、Jakarta 44 件を実行ログから抽出し、1,174 クラスごとの期待件数と照合した。修正ごとの最新成功結果を集約している。参照環境は OpenJDK 25.0.2 と GlassFish Embedded 8.0.0 で 38,897 件成功。参照環境で追加された 1,560 件は unjw の実績に含めない。JUnit ソース計 2,675 クラスはすべて javac の解析診断なし。
- tests 配下の 5,140 ファイルを走査した。Java の個別テスト 3,699 ファイル、補助ツール 15 ファイル、シェル内の Java 337 断片を型解析した。他の資料やスクリプトも完全修飾名と内部名を探索した。個別テストはソース上の候補で、全件の実行成功は確認していない。比較用の参照側コードや呼ばれない関数も含み得る。
- 解析に診断があった 529 単位を個別に再解析し、147 単位で改善した結果を採用した。旧 javax.servlet などは作業用コピーの import を Jakarta に対応させた。なお 219 Java ファイルと 171 断片に診断が残り、解決できた参照だけ採用した。専用モジュール、異なる JDK、外部依存、スクリプトによる組み立てなどが影響する。
- コンパイラ入力は unjw 側 973 断片と参照専用 1,920 断片を抽出した。エラーを期待する入力もあり、各 175、1,448 断片で診断が出た。うち参照専用 5 断片は javac の解析自体が完了せず、units.tsv に -1 を記録した。これらは JUnit の失敗を意味しない。

## ZIP の使い方

全宣言は apis.tsv、主対象の直接使用なしは no_direct.tsv、さらに使用のみと検証候補 1 単位を含めた 34,841 件は gaps.tsv。個別に追うには次の手順を使う。

1. apis.tsv で class、name、descriptor を検索し id を控える。example は代表例のみ。
2. references.tsv の id、型全体なら class_id で絞る。source と line が元ファイルを指す。コンパイラ入力は fixture 定義行を示す。assert、guard、output は重複し得るので、検証候補の合計には signals を使う。
3. cases.tsv の Jupiter ID、reference_cases.tsv の参照環境のケース名と照合する。units.tsv で解析診断と個別再解析の採否、files.tsv で tests 全体、mentions.tsv で名前による手掛かりを確認する。unit は抽出断片を対応付ける識別子として使う。
4. [再集計手順](../../tools/api-audit/README.md) を参照。ZIP にはテスト本体や外部 JAR は同梱していない。
