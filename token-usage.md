# Token usage

Counted 2026-11-21 22:49 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:49:11.363Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,718 |
| Input, uncached | 5,642 |
| Input, written to cache | 6,733,105 |
| Input, read from cache | 1,035,792,461 |
| **Input, all** | **1,042,531,208** |
| **Output** (including thinking) | **1,914,629** |
| of which thinking | 675,639 |
| **Input + output** | **1,044,445,837** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 835 | 192,929,439 | 445,378 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,718 | 1,042,531,208 | 1,914,629 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,718 | 1,042,531,208 | 1,914,629 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,886 | 847,659,512 | 1,442,100 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 832 | 194,871,696 | 472,529 |
