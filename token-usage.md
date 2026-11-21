# Token usage

Counted 2026-11-21 21:40 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-farm-clear` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T21:40:21.824Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,818 |
| Input, uncached | 3,776 |
| Input, written to cache | 5,450,188 |
| Input, read from cache | 815,812,804 |
| **Input, all** | **821,266,768** |
| **Output** (including thinking) | **1,409,156** |
| of which thinking | 548,746 |
| **Input + output** | **822,675,924** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 277 | 65,777,710 | 156,881 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,818 | 821,266,768 | 1,409,156 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,818 | 821,266,768 | 1,409,156 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,818 | 821,266,768 | 1,409,156 |
