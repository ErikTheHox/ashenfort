# Token usage

Counted 2026-11-21 22:37 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:37:18.967Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,668 |
| Input, uncached | 5,536 |
| Input, written to cache | 6,668,094 |
| Input, read from cache | 1,017,672,414 |
| **Input, all** | **1,024,346,044** |
| **Output** (including thinking) | **1,887,437** |
| of which thinking | 671,354 |
| **Input + output** | **1,026,233,481** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 785 | 174,744,275 | 418,186 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,668 | 1,024,346,044 | 1,887,437 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,668 | 1,024,346,044 | 1,887,437 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,864 | 838,592,364 | 1,431,794 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 804 | 185,753,680 | 455,643 |
