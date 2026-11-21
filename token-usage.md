# Token usage

Counted 2026-11-21 08:15 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T08:15:24.069Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,563 |
| Input, uncached | 3,250 |
| Input, written to cache | 5,045,438 |
| Input, read from cache | 753,239,354 |
| **Input, all** | **758,288,042** |
| **Output** (including thinking) | **1,260,339** |
| of which thinking | 490,040 |
| **Input + output** | **759,548,381** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 22 | 2,798,984 | 8,064 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,563 | 758,288,042 | 1,260,339 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,563 | 758,288,042 | 1,260,339 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,563 | 758,288,042 | 1,260,339 |
