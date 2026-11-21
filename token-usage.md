# Token usage

Counted 2026-11-21 23:25 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T23:25:05.354Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,819 |
| Input, uncached | 5,856 |
| Input, written to cache | 6,881,699 |
| Input, read from cache | 1,078,415,438 |
| **Input, all** | **1,085,302,993** |
| **Output** (including thinking) | **1,993,431** |
| of which thinking | 710,242 |
| **Input + output** | **1,087,296,424** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 936 | 235,701,224 | 524,180 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,819 | 1,085,302,993 | 1,993,431 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,819 | 1,085,302,993 | 1,993,431 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,937 | 871,954,222 | 1,495,947 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 882 | 213,348,771 | 497,484 |
