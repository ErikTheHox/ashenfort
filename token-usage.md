# Token usage

Counted 2026-11-21 22:14 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-mine-batch` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:14:36.138Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,859 |
| Input, uncached | 3,864 |
| Input, written to cache | 5,492,525 |
| Input, read from cache | 831,112,966 |
| **Input, all** | **836,609,355** |
| **Output** (including thinking) | **1,430,345** |
| of which thinking | 554,320 |
| **Input + output** | **838,039,700** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 318 | 81,120,297 | 178,070 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,859 | 836,609,355 | 1,430,345 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,859 | 836,609,355 | 1,430,345 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,859 | 836,609,355 | 1,430,345 |
