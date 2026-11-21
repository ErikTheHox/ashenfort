# Token usage

Counted 2026-11-21 08:10 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T08:10:07.586Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,559 |
| Input, uncached | 3,242 |
| Input, written to cache | 5,042,852 |
| Input, read from cache | 752,709,681 |
| **Input, all** | **757,755,775** |
| **Output** (including thinking) | **1,258,627** |
| of which thinking | 489,780 |
| **Input + output** | **759,014,402** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 18 | 2,266,717 | 6,352 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,559 | 757,755,775 | 1,258,627 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,559 | 757,755,775 | 1,258,627 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,559 | 757,755,775 | 1,258,627 |
