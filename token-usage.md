# Token usage

Counted 2026-11-16 09:19 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-16T08:16:24.968Z to 2026-11-16T09:18:54.921Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 103 |
| Input, uncached | 226 |
| Input, written to cache | 295,421 |
| Input, read from cache | 15,461,862 |
| **Input, all** | **15,757,509** |
| **Output** (including thinking) | **135,814** |
| of which thinking | 86,783 |
| **Input + output** | **15,893,323** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-16 | 103 | 15,757,509 | 135,814 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 96 | 15,522,846 | 126,886 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 96 | 15,522,846 | 126,886 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
