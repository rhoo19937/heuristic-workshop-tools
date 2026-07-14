# A - 石油王Xの憂鬱: ローカルテストツール

Rust の実行環境が必要です。ツールのディレクトリで以下を実行してください。

```bash
cargo run -r --bin gen seeds.txt
```

これにより `in/0000.txt` から `in/0099.txt` が生成されます。生成には `rand` クレートの `StdRng` を使用します。各ファイルには、初期状態と、1000 ターン分の「次の客」と「各タンクを交換したときの容量」があらかじめ記録されています。`tester` は乱数を生成しないため、同じ `in` と出力から常に同じ遷移を再現できます。

`in.txt` を1ケース、`cmd` を解答プログラムの実行コマンドとすると、次のように実行します。

```bash
cargo run -r --bin tester cmd < in.txt > out.txt
```

スコアは標準エラー出力に表示され、解答プログラムの各行の出力は `out.txt` に保存されます。

例：

```bash
cargo run -r --bin tester ./a.out < in/0000.txt > out.txt
cargo run -r --bin tester python3 main.py < in/0000.txt > out.txt
```

`gen` に渡す `seeds.txt` は、1行に1つの符号なし64ビット整数の seed を書いたファイルです。出力先を変える場合は `--dir` を指定します。

```bash
cargo run -r --bin gen seeds.txt --dir in2
```

将来の `vis` も同じ `in.txt` と `out.txt` を入力として使う想定です。

## Web ビジュアライザ

`vis.html` をブラウザで開き、`in/0000.txt` と `out/0000.txt` をそれぞれ読み込んでください。AHC の Web ビジュアライザと同様に、操作前の各ターンの状態をスライダー・再生ボタンで確認できます。タンク内の石油量、客の要求量・残り時間、操作、累積得点を表示します。
