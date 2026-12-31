# API 照合の再集計

リポジトリのルートで JDK 25 と Python 3.10 以降を使う。前提は今回の実行記録 target/junit-all/summary.tsv、同ディレクトリの実行ログと resume のログ、java/openjdk と java/jakartaeetcl の参照実行後の target/test-classes と target/surefire-reports。これらの未追跡データはクリーンな checkout にはない。実行記録の件数とソースの対応が崩れた場合は集計を停止する。既存の出力を混ぜないよう、初回は空の target/api-review で開始する。

```bash
set -eu
d=target/api-review
mkdir -p "$d/bin"
UNJW_API_OUTPUT="$PWD/$d/runtime" tools/low-load cargo test --offline --locked --lib -- --ignored export_java_se_declarations export_jakarta_declarations
python3 tools/api-audit/jars.py
tools/low-load --test api-audit-javac javac -proc:none -d "$d/bin" tests/JavaSeDeclarations.java tools/api-audit/*.java
tools/low-load --test api-audit-inventory java -Xmx1100m -cp "$d/bin" Inventory "$d/runtime" "$d/inventory.tsv" "$d/jars.txt"
python3 tools/api-audit/prepare.py
tools/low-load --test api-audit-evidence java -Xmx2300m -cp "$d/bin" Evidence "$d/batches.tsv" "$d/refs.tsv"
python3 tools/api-audit/retry.py
tools/low-load --test api-audit-evidence java -Xmx1600m -cp "$d/bin" Evidence "$d/retry.tsv" "$d/isolated.tsv"
python3 tools/api-audit/report.py
```

jars.py は tests/compare-jakarta-api.sh と tests/jakarta-extension-jars.sh にある固定バージョンを利用する。MAVEN_REPO_LOCAL または UNJW_JAKARTA_API_DIR にない JAR は Maven Central から作業ディレクトリへ取得する。再解析は未解決呼び出し数、次にエラー数の少ない結果を採用する。集計後は docs/api-audit の HTML、ZIP、集計表が更新される。調査時点の解説と優先候補は手動で見直す。

## java/others の照合

既存の docs/api-audit/api-audit.zip に収録した gaps.tsv と現在の追加テストを照合する場合は、リポジトリのルートで次の順に実行する。

```bash
tools/low-load mvn -B -f java/pom.xml -pl others clean test -Dothers.audit=true
python3 tools/api-audit/others.py
```

others.py は全テストの Surefire XML からクラスパスと実行記録を取得し、内部で tools/low-load を使って Evidence.java を実行する。テストが失敗またはスキップされた場合、テストファイルよりもレポートが古い場合、javac の解析が不完全な場合は集計を停止する。メソッドの直接参照がない場合に限り、テスト中に呼び出しに成功した記録を runtime-invocation として別集計する。動作テスト中にリフレクションで読み取ったフィールドは runtime-field として照合する。メンバー参照のない型については、API の返却値に対する型検証に成功した記録を runtime-instance として別集計する。API が返した Class オブジェクトと期待する型が一致した記録は runtime-type として区別する。出力は docs/api-audit/others.zip と docs/api-audit/README.md の照合表。
