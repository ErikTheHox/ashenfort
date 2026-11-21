# Token usage

Counted 2026-11-21 22:30 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-18T10:27:00.587Z to 2026-11-21T22:30:26.883Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 2,658 |
| Input, uncached | 5,514 |
| Input, written to cache | 6,657,873 |
| Input, read from cache | 1,014,712,673 |
| **Input, all** | **1,021,376,060** |
| **Output** (including thinking) | **1,882,281** |
| of which thinking | 670,841 |
| **Input + output** | **1,023,258,341** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-18 | 826 | 387,395,783 | 682,993 |
| 2026-11-19 | 565 | 317,591,132 | 481,869 |
| 2026-11-20 | 492 | 144,614,854 | 304,389 |
| 2026-11-21 | 775 | 171,774,291 | 413,030 |

## By agent

| Agent | Requests | Input, all | Output |
|---|---:|---:|---:|
| main | 2,658 | 1,021,376,060 | 1,882,281 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-opus-5-5 | 2,658 | 1,021,376,060 | 1,882,281 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/34d41504-07fc-4576-af3e-ba2970f662c9.jsonl` | 1,864 | 838,592,364 | 1,431,794 |
| `-home-claude-dev/cceac610-e9ce-4e65-a339-e5d21403468c.jsonl` | 794 | 182,783,696 | 450,487 |
