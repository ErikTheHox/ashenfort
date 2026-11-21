# Token usage

Counted 2026-11-21 23:54 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-dead-route` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T23:53:59.699Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,981 |
| Input, uncached | 4,128 |
| Input, written to cache | 5,679,945 |
| Input, read from cache | 890,561,877 |
| **Input, all** | **896,245,950** |
| **Output** (including thinking) | **1,530,552** |
| of which thinking | 601,147 |
| **Input + output** | **897,776,502** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 440 | 140,756,892 | 278,277 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,981 | 896,245,950 | 1,530,552 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,981 | 896,245,950 | 1,530,552 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,981 | 896,245,950 | 1,530,552 |
