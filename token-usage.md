# Token usage

Counted 2026-11-16 10:07 by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code
sessions that worked in a `final-defense` folder, on every machine that has run the script,
covering 2026-11-16T08:16:24.968Z to 2026-11-16T10:07:51.473Z (UTC).
Each model request is counted once (by message id). The request still in progress when this
was counted, and context-compaction summaries, are not in the transcripts and so not included.

## Totals

| | Tokens |
|---|---:|
| Model requests | 218 |
| Input, uncached | 486 |
| Input, written to cache | 506,247 |
| Input, read from cache | 58,548,412 |
| **Input, all** | **59,055,145** |
| **Output** (including thinking) | **274,995** |
| of which thinking | 161,237 |
| **Input + output** | **59,330,140** |

## By day

| Day | Requests | Input, all | Output |
|---|---:|---:|---:|
| 2026-11-16 | 218 | 59,055,145 | 274,995 |

## By model

| Model | Requests | Input, all | Output |
|---|---:|---:|---:|
| claude-haiku-5-5 | 7 | 234,663 | 8,928 |
| claude-opus-5-5 | 211 | 58,820,482 | 266,067 |

## By transcript

| Transcript | Requests | Input, all | Output |
|---|---:|---:|---:|
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6.jsonl` | 211 | 58,820,482 | 266,067 |
| `-home-claude-dev/5a6feed5-1aa9-4e98-96b0-4d7b39dc4db6/subagents/agent-a601557b9d157ef72.jsonl` | 7 | 234,663 | 8,928 |
