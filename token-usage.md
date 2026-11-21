# Token usage

Counted 2026-11-21 21:35 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-farm-clear` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T21:35:33.492Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,815 |
| Input, uncached | 3,770 |
| Input, written to cache | 5,448,214 |
| Input, read from cache | 814,762,143 |
| **Input, all** | **820,214,127** |
| **Output** (including thinking) | **1,407,831** |
| of which thinking | 548,708 |
| **Input + output** | **821,621,958** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 274 | 64,725,069 | 155,556 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,815 | 820,214,127 | 1,407,831 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,815 | 820,214,127 | 1,407,831 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,815 | 820,214,127 | 1,407,831 |
