# Token usage

Counted 2026-11-21 20:14 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-minimap` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T20:14:20.767Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,758 |
| Input, uncached | 3,652 |
| Input, written to cache | 5,386,859 |
| Input, read from cache | 796,600,391 |
| **Input, all** | **801,990,902** |
| **Output** (including thinking) | **1,378,727** |
| of which thinking | 538,590 |
| **Input + output** | **803,369,629** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 217 | 46,501,844 | 126,452 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,758 | 801,990,902 | 1,378,727 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,758 | 801,990,902 | 1,378,727 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,758 | 801,990,902 | 1,378,727 |
