# Token usage

Counted 2026-11-21 22:08 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-mine-batch` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:08:02.971Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,851 |
| Input, uncached | 3,848 |
| Input, written to cache | 5,485,297 |
| Input, read from cache | 827,989,437 |
| **Input, all** | **833,478,582** |
| **Output** (including thinking) | **1,426,358** |
| of which thinking | 553,979 |
| **Input + output** | **834,904,940** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 310 | 77,989,524 | 174,083 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,851 | 833,478,582 | 1,426,358 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,851 | 833,478,582 | 1,426,358 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,851 | 833,478,582 | 1,426,358 |
