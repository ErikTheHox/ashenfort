# Token usage

Counted 2026-11-21 21:41 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-farm-clear` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T21:41:25.245Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,820 |
| Input, uncached | 3,780 |
| Input, written to cache | 5,451,134 |
| Input, read from cache | 816,516,487 |
| **Input, all** | **821,971,401** |
| **Output** (including thinking) | **1,409,616** |
| of which thinking | 548,746 |
| **Input + output** | **823,381,017** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 279 | 66,482,343 | 157,341 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,820 | 821,971,401 | 1,409,616 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,820 | 821,971,401 | 1,409,616 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,820 | 821,971,401 | 1,409,616 |
