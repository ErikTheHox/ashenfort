# Token usage

Counted 2026-11-21 20:22 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T20:10:59.256Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,394 |
| Input, uncached | 4,966 |
| Input, written to cache | 6,375,998 |
| Input, read from cache | 940,771,231 |
| **Input, all** | **947,152,195** |
| **Output** (including thinking) | **1,737,915** |
| of which thinking | 629,535 |
| **Input + output** | **948,890,110** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 511 | 97,550,426 | 268,664 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,394 | 947,152,195 | 1,737,915 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,394 | 947,152,195 | 1,737,915 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,719 | 791,560,668 | 1,353,642 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 675 | 155,591,527 | 384,273 |
