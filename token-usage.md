# Token usage

Counted 2026-11-21 23:49 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-dead-route` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T23:49:17.912Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,978 |
| Input, uncached | 4,122 |
| Input, written to cache | 5,677,822 |
| Input, read from cache | 888,820,204 |
| **Input, all** | **894,502,148** |
| **Output** (including thinking) | **1,529,198** |
| of which thinking | 601,147 |
| **Input + output** | **896,031,346** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 437 | 139,013,090 | 276,923 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,978 | 894,502,148 | 1,529,198 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,978 | 894,502,148 | 1,529,198 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,978 | 894,502,148 | 1,529,198 |
