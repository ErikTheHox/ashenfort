# Token usage

Counted 2026-11-21 23:14 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-camp-tents` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T23:14:30.008Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,933 |
| Input, uncached | 4,024 |
| Input, written to cache | 5,608,968 |
| Input, read from cache | 864,287,103 |
| **Input, all** | **869,900,095** |
| **Output** (including thinking) | **1,493,767** |
| of which thinking | 584,591 |
| **Input + output** | **871,393,862** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 392 | 114,411,037 | 241,492 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,933 | 869,900,095 | 1,493,767 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,933 | 869,900,095 | 1,493,767 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,933 | 869,900,095 | 1,493,767 |
