# Token usage

Counted 2026-11-21 22:59 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:59:36.682Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,725 |
| Input, uncached | 5,656 |
| Input, written to cache | 6,736,335 |
| Input, read from cache | 1,038,189,377 |
| **Input, all** | **1,044,931,368** |
| **Output** (including thinking) | **1,917,188** |
| of which thinking | 675,639 |
| **Input + output** | **1,046,848,556** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 842 | 195,329,599 | 447,937 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,725 | 1,044,931,368 | 1,917,188 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,725 | 1,044,931,368 | 1,917,188 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,886 | 847,659,512 | 1,442,100 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 839 | 197,271,856 | 475,088 |
