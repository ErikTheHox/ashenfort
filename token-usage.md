# Token usage

Counted 2026-11-21 19:54 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-more-immigrants` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T19:54:39.197Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,719 |
| Input, uncached | 3,570 |
| Input, written to cache | 5,342,407 |
| Input, read from cache | 786,214,691 |
| **Input, all** | **791,560,668** |
| **Output** (including thinking) | **1,353,642** |
| of which thinking | 528,684 |
| **Input + output** | **792,914,310** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 178 | 36,071,610 | 101,367 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,719 | 791,560,668 | 1,353,642 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,719 | 791,560,668 | 1,353,642 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,719 | 791,560,668 | 1,353,642 |
