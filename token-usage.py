#!/usr/bin/env python3
"""Counts the tokens Claude Code has used on this project and writes token-usage.md.

Reads every session transcript (and subagent transcript) under
~/.claude/projects/-mnt-f-dev-final-defense/. Each model request is counted
once, by message id, using the last usage record written for it.
Run: python3 token-usage.py
"""
import datetime
import glob
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SOURCE = os.path.expanduser("~/.claude/projects/-mnt-f-dev-final-defense")
OUT = os.path.join(HERE, "token-usage.md")

requests = {}  # message id -> (file, model, timestamp, usage)
for path in sorted(glob.glob(os.path.join(SOURCE, "**", "*.jsonl"), recursive=True)):
    name = os.path.relpath(path, SOURCE)
    with open(path, encoding="utf-8") as f:
        for line in f:
            try:
                d = json.loads(line)
            except json.JSONDecodeError:
                continue
            m = d.get("message") if d.get("type") == "assistant" else None
            if not isinstance(m, dict) or not m.get("usage") or not m.get("id"):
                continue
            if m.get("model") == "<synthetic>":
                continue
            requests[m["id"]] = (name, m.get("model", "?"), d.get("timestamp", ""), m["usage"])


def tally(rows):
    t = dict(n=0, fresh=0, write=0, read=0, out=0, think=0)
    for _, _, _, u in rows:
        t["n"] += 1
        t["fresh"] += u.get("input_tokens", 0)
        t["write"] += u.get("cache_creation_input_tokens", 0)
        t["read"] += u.get("cache_read_input_tokens", 0)
        t["out"] += u.get("output_tokens", 0)
        t["think"] += (u.get("output_tokens_details") or {}).get("thinking_tokens", 0)
    t["input"] = t["fresh"] + t["write"] + t["read"]
    return t


rows = list(requests.values())
total = tally(rows)
stamps = sorted(r[2] for r in rows if r[2])
now = datetime.datetime.now().strftime("%Y-%m-%d %H:%M")
f = lambda x: f"{x:,}"

lines = [
    "# Token usage",
    "",
    f"Counted {now} by `token-usage.py` from the Claude Code session transcripts for this project",
    f"(`~/.claude/projects/-mnt-f-dev-final-defense/`), covering {stamps[0] if stamps else '-'} to {stamps[-1] if stamps else '-'} (UTC).",
    "Each model request is counted once (by message id). The request still in progress when this",
    "was counted, and context-compaction summaries, are not in the transcripts and so not included.",
    "",
    "## Totals",
    "",
    "| | Tokens |",
    "|---|---:|",
    f"| Model requests | {f(total['n'])} |",
    f"| Input, uncached | {f(total['fresh'])} |",
    f"| Input, written to cache | {f(total['write'])} |",
    f"| Input, read from cache | {f(total['read'])} |",
    f"| **Input, all** | **{f(total['input'])}** |",
    f"| **Output** (including thinking) | **{f(total['out'])}** |",
    f"| of which thinking | {f(total['think'])} |",
    f"| **Input + output** | **{f(total['input'] + total['out'])}** |",
    "",
]


def table(title, key):
    groups = {}
    for r in rows:
        groups.setdefault(key(r), []).append(r)
    out = [f"## {title}", "", f"| {title.split()[-1].capitalize()} | Requests | Input, all | Output |", "|---|---:|---:|---:|"]
    for k in sorted(groups):
        t = tally(groups[k])
        out.append(f"| {k} | {f(t['n'])} | {f(t['input'])} | {f(t['out'])} |")
    return out + [""]


lines += table("By day", lambda r: r[2][:10] or "?")
lines += table("By model", lambda r: r[1])
lines += table("By transcript", lambda r: f"`{r[0]}`")

with open(OUT, "w", encoding="utf-8") as out:
    out.write("\n".join(lines))
print(f"{OUT}: {f(total['n'])} requests, {f(total['input'] + total['out'])} tokens")
