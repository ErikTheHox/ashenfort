# Token usage

Counted 2026-11-21 20:14 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-minimap` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T20:14:28.992Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,760 |
| Input, uncached | 3,656 |
| Input, written to cache | 5,387,808 |
| Input, read from cache | 797,176,425 |
| **Input, all** | **802,567,889** |
| **Output** (including thinking) | **1,379,453** |
| of which thinking | 538,590 |
| **Input + output** | **803,947,342** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 219 | 47,078,831 | 127,178 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,760 | 802,567,889 | 1,379,453 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,760 | 802,567,889 | 1,379,453 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,760 | 802,567,889 | 1,379,453 |
