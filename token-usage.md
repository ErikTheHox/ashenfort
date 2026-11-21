# Token usage

Counted 2026-11-21 22:51 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:42:24.411Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,886 |
| Input, uncached | 3,922 |
| Input, written to cache | 5,521,260 |
| Input, read from cache | 842,134,330 |
| **Input, all** | **847,659,512** |
| **Output** (including thinking) | **1,442,100** |
| of which thinking | 556,055 |
| **Input + output** | **849,101,612** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 345 | 92,170,454 | 189,825 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,886 | 847,659,512 | 1,442,100 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,886 | 847,659,512 | 1,442,100 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,886 | 847,659,512 | 1,442,100 |
