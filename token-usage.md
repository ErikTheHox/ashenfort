# Token usage

Counted 2026-11-21 19:54 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `fd-more-immigrants` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T19:54:24.097Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,717 |
| Input, uncached | 3,566 |
| Input, written to cache | 5,341,181 |
| Input, read from cache | 785,729,974 |
| **Input, all** | **791,074,721** |
| **Output** (including thinking) | **1,352,574** |
| of which thinking | 528,684 |
| **Input + output** | **792,427,295** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 176 | 35,585,663 | 100,299 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,717 | 791,074,721 | 1,352,574 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,717 | 791,074,721 | 1,352,574 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,717 | 791,074,721 | 1,352,574 |
