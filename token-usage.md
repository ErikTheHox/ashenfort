# Token usage

Counted 2026-11-21 22:01 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `carpenter-orders` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T21:51:20.380Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,823 |
| Input, uncached | 3,786 |
| Input, written to cache | 5,454,072 |
| Input, read from cache | 817,576,359 |
| **Input, all** | **823,034,217** |
| **Output** (including thinking) | **1,411,514** |
| of which thinking | 549,011 |
| **Input + output** | **824,445,731** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 282 | 67,545,159 | 159,239 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,823 | 823,034,217 | 1,411,514 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,823 | 823,034,217 | 1,411,514 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,823 | 823,034,217 | 1,411,514 |
