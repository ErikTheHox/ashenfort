# Token usage

Counted 2026-11-21 19:09 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T19:09:56.563Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 1,583 |
| Input, uncached | 3,292 |
| Input, written to cache | 5,171,529 |
| Input, read from cache | 756,031,110 |
| **Input, all** | **761,205,931** |
| **Output** (including thinking) | **1,270,892** |
| of which thinking | 493,449 |
| **Input + output** | **762,476,823** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 150 | 50,502,143 | 87,413 |
| 2026-11-21 | 42 | 5,716,873 | 18,617 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 1,583 | 761,205,931 | 1,270,892 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 1,583 | 761,205,931 | 1,270,892 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,583 | 761,205,931 | 1,270,892 |
