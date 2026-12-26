# pdd-code ——『証明駆動開発：AI が書いた Rust のコードを Verus で証明する』のサンプルコード

[English README](README.md)

リポジトリ：https://github.com/ChisouPublishing/pdd-code

英語版と日本語版の本で共通に使う。1 つの題材「**チェックアウトの核**」（送料、ストアクレジットの振替、ログイン、注文の状態機械、在庫の引当、AI エージェントのファイル・コマンドのガードレール）を、章を追って作っていく。

## フォルダー

| 場所 | 内容 | ラベル |
|---|---|---|
| `verus/` | Verus で検証する核。章ごとに 1 ファイル。**通る**ことを確かめる。 | Proven |
| `expect-fail/` | わざと誤った契約・不変条件。**落ちる**ことを確かめる。 | — |
| `mutants/` | `ensures` の節ごとに 1 つ植えるバグ（*killed* を期待）と、弱い仕様のミュータント（*survives* を期待）。 | — |
| `trusted/` | Verus から見えない部分（時計・パスワード・ファイルシステム・ロック）のアダプターと、それを裏付けるテスト。 | Trusted＋Tested |
| `scripts/` | `verify.py`、`mutants.py`（空虚さの検査を含む）、`check_mirror.py`、`label_report.py`、`check_all.sh` | |
| `ci/pdd-verify.yml` | GitHub Actions のひな形（第16章）。このリポジトリでは `.github/workflows/` の写しが動く | |
| `pdd-kit-run/` | PDD Kit 0.0.18 を実際に動かした記録（第17章） | |
| `LABELS.md` | 4 ラベルの台帳：Proven／Tested／Trusted／Not applicable | |
| `specs/001-checkout-core/` | 機能を Spec Kit の形で書いたもの（手書き） | |
| `plans/`・`research/` | PDD Kit の `plans/__plan__.md` に倣った意図アーティファクト（手書き） | |
| `docs/adr/` | サンプルの ADR | |
| `docs/openspec-example/` | Spec Delta を含む OpenSpec の変更の例（手書き） | |
| `VALIDATION.md` | 何を、どのバージョンで実行し、結果はどうだったか | |

Spec Kit・OpenSpec・PDD Kit の文書は、層の関係（第3章）を見せるために、**各ツールの形に倣って手で書いたもの**であり、ツールの出力ではない。

## 章との対応

| 章 | ファイル |
|---|---|
| 1、3.6 | `trusted/src/shipping.rs`（例のテストは 5000 を見落とす）、`expect-fail/ch07_shipping_off_by_one.rs` |
| 2 | `verus/ch02_divide.rs`、`expect-fail/ch02_divide_no_requires.rs` |
| 6、14 | `verus/ch14_weak_specs.rs`、`mutants/ch14_weak_specs.json` |
| 7 | `verus/ch07_first_proof.rs`、`expect-fail/ch07_*.rs` |
| 8 | `verus/ch08_transfer.rs`、`mutants/ch08_transfer.json` |
| 9 | `verus/ch09_login.rs`、`trusted/src/{password,clock}.rs` |
| 10 | `verus/ch10_order_state.rs`、`trusted/src/typestate.rs` |
| 11 | `verus/ch11_stock.rs`、`trusted/src/guarded.rs` |
| 12 | `verus/ch12_sandbox.rs`、`trusted/src/fs_guard.rs` |
| 13 | `verus/ch13_contradiction.rs`、`expect-fail/ch13_vacuity_probe.rs` |
| 14 | `scripts/mutants.py`、`mutants/*.json` |
| 16 | `ci/pdd-verify.yml`、`scripts/label_report.py` |
| 17 | `pdd-kit-run/` |

## 必要なもの

- Verus **0.2026.12.20.7c69201**（https://github.com/verus-lang/verus/releases）と、その `version.json` が指定する Rust ツールチェーン（**1.100.1**）：`rustup toolchain install 1.100.1`
- Python 3.10 以上。`trusted/` には stable の Rust。

## 実行

```sh
git clone https://github.com/ChisouPublishing/pdd-code.git
cd pdd-code
export VERUS=/path/to/verus-arm64-macos/verus   # Linux は verus-x86-linux/verus
python3 scripts/verify.py                 # どのファイルも期待どおりに通る／落ちる
python3 scripts/mutants.py --vacuity      # ミュータントが殺される／弱い仕様では生き残る
python3 scripts/check_mirror.py           # 素の Rust の写しが証明済みの本体と同じ
(cd trusted && cargo test)                # Trusted の前提を Tested で裏付ける
scripts/check_all.sh                      # 上の全部
```

## PDD Kit について

このコードの実行に PDD Kit は**要らない**。例外は、実際に動かした記録の `pdd-kit-run/` だけで、PDD Kit が固定した別のバージョンの Verus を使い、`trust` の検査には PDD Kit が要る（`pdd-kit-run/README.md`）。本では、PDD Kit（githubnext/pdd-kit、MIT、Microsoft Research と GitHub Next の研究プロトタイプ）の `pdd-plan`／`pdd-prove`／`pdd-ship` がどこに当てはまるかを示す。略称が同じ別プロジェクト `itai-gendler/pdd-kit`（Product-Driven Development、`npx pdd-toolkit`）と取り違えないこと。

## パスと CI

本の中のパスは `pdd-code/...` と書いてある。このリポジトリの最上位フォルダーからの相対パスと同じである（`pdd-code/verus/ch08_transfer.rs` は、ここでは `verus/ch08_transfer.rs`）。`ci/pdd-verify.yml` は第16章のひな形である。このリポジトリでは同じファイルを `.github/workflows/pdd-verify.yml` に置き、`main` へのプッシュとプルリクエストのたびに GitHub Actions で動かしている（結果は `VALIDATION.md` と `results/ci/`）。

## ライセンス

MIT（`LICENSE`）
