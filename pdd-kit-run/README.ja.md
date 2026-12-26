# PDD Kit の実行記録（第17章）

2026-12-26 に [PDD Kit](https://github.com/githubnext/pdd-kit) 0.0.18 を実際に動かし、誤りのある関数から `proved` まで進めた記録。
最上位の `plans/`・`research/` は手書きだが、`shipping/plans/`・`shipping/research/` は、実行中にエージェントが書いたもの。

| 場所 | 内容 |
|---|---|
| `shipping/` | 実行後のクレートと、その計画・調査 |
| `evidence/prompts/` | 入力した依頼文の全文 |
| `evidence/replies/` | 各セッションの最後の応答の原文（手元のパスだけ `<work>`・`~` に置き換え） |
| `evidence/checks/` | 修正前と修正後の道具の出力（実行後に取り直したもの）と、`mutate`・`spec-quality` の実行時の出力（`3-`）、2026-12-27 の再実行（`4-`。契約を変える検査は再現できなかった） |
| `evidence/timeline.json` | 開始・終了の時刻、作者のモデル、CLI が表示した費用（累計） |

役割、行っていないこと（`pdd-ship`）、再実行の方法は英語の `README.md` を参照。
