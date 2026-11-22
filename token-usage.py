#!/usr/bin/env python3
"""Counts the tokens Claude Code has used on this project and writes token-usage.md.

Reads the session transcripts (and subagent transcripts) under ~/.claude/projects/
of every session that worked in this project: one with a working directory whose
path contains this folder's name. Each model request is counted once, by message
id, using the last usage record written for it.

Each machine only sees its own transcripts, so the requests are kept in
token-usage.csv: a run adds this machine's requests to it, and token-usage.md
is built from the whole file. Run on every machine that works on the project.

Agents working side by side: each row carries the agent that counted it
(`--agent NAME`, `main` if not given). Run from inside a Claude Code session
(CLAUDE_CODE_SESSION_ID set), a run counts only that session's transcripts -
its own and its subagents', whatever folder the session was started in - so
two agents on one machine never both write each other's requests. The rows are kept in one block per agent (`main` last),
each in time order, so two agents' commits add lines in different places.
Run: python3 token-usage.py [--agent NAME]
"""
import argparse
import csv
import datetime
import glob
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
NAME = os.path.basename(HERE)
ROOT = os.path.expanduser("~/.claude/projects")
LEDGER = os.path.join(HERE, "token-usage.csv")
OUT = os.path.join(HERE, "token-usage.md")
FIELDS = ["id", "timestamp", "model", "transcript", "input", "cache_write", "cache_read", "output", "thinking", "agent"]
NUMBERS = FIELDS[4:9]
ARGS = argparse.ArgumentParser(description="Count this project's Claude Code tokens.")
ARGS.add_argument("--agent", default="main", help="the agent counting (default: main)")
AGENT = ARGS.parse_args().agent
MINE = os.environ.get("CLAUDE_CODE_SESSION_ID", "")
CWD = re.compile(r'"cwd":"[^"]*' + re.escape(NAME))


def session(path):
    """<project folder>/<session id>, for a session's transcript and its subagents' alike."""
    parts = os.path.relpath(path, ROOT).split(os.sep)
    return parts[0] + "/" + parts[1].removesuffix(".jsonl")


files = sorted(glob.glob(os.path.join(ROOT, "*", "**", "*.jsonl"), recursive=True))
ours = set()
for path in files:
    with open(path, encoding="utf-8", errors="replace") as f:
        if CWD.search(f.read()):
            ours.add(session(path))

requests = {}  # message id -> row
if os.path.exists(LEDGER):
    with open(LEDGER, encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            requests[row["id"]] = {k: int(row[k]) if k in NUMBERS else row.get(k) or "main" for k in FIELDS}

for path in files:
    # (Inside a session: that session, whatever folder it was started in.)
    if not session(path).endswith("/" + MINE) if MINE else session(path) not in ours:
        continue
    name = os.path.relpath(path, ROOT)
    with open(path, encoding="utf-8", errors="replace") as f:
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
            u = m["usage"]
            # (A request already counted keeps the agent that counted it.)
            agent = requests.get(m["id"], {}).get("agent", AGENT)
            requests[m["id"]] = {
                "id": m["id"],
                "timestamp": d.get("timestamp", ""),
                "model": m.get("model", "?"),
                "transcript": name,
                "input": u.get("input_tokens", 0),
                "cache_write": u.get("cache_creation_input_tokens", 0),
                "cache_read": u.get("cache_read_input_tokens", 0),
                "output": u.get("output_tokens", 0),
                "thinking": (u.get("output_tokens_details") or {}).get("thinking_tokens", 0),
                "agent": agent,
            }

rows = sorted(requests.values(), key=lambda r: (r["agent"] == "main", r["agent"], r["timestamp"], r["id"]))
with open(LEDGER, "w", encoding="utf-8", newline="") as f:
    w = csv.DictWriter(f, fieldnames=FIELDS, lineterminator="\n")
    w.writeheader()
    w.writerows(rows)


def tally(rows):
    t = dict(n=len(rows), **{k: sum(r[k] for r in rows) for k in NUMBERS})
    t["all"] = t["input"] + t["cache_write"] + t["cache_read"]
    return t


total = tally(rows)
stamps = [r["timestamp"] for r in rows if r["timestamp"]]
now = datetime.datetime.now().strftime("%Y-%m-%d %H:%M")
f = lambda x: f"{x:,}"

lines = [
    "# Token usage",
    "",
    f"Counted {now} by `token-usage.py` from `token-usage.csv`: every model request of the Claude Code",
    f"sessions that worked in a `{NAME}` folder, on every machine that has run the script,",
    f"covering {stamps[0] if stamps else '-'} to {stamps[-1] if stamps else '-'} (UTC).",
    "Each model request is counted once (by message id). The request still in progress when this",
    "was counted, and context-compaction summaries, are not in the transcripts and so not included.",
    "",
    "## Totals",
    "",
    "| | Tokens |",
    "|---|---:|",
    f"| Model requests | {f(total['n'])} |",
    f"| Input, uncached | {f(total['input'])} |",
    f"| Input, written to cache | {f(total['cache_write'])} |",
    f"| Input, read from cache | {f(total['cache_read'])} |",
    f"| **Input, all** | **{f(total['all'])}** |",
    f"| **Output** (including thinking) | **{f(total['output'])}** |",
    f"| of which thinking | {f(total['thinking'])} |",
    f"| **Input + output** | **{f(total['all'] + total['output'])}** |",
    "",
]


def table(title, key):
    groups = {}
    for r in rows:
        groups.setdefault(key(r), []).append(r)
    out = [f"## {title}", "", f"| {title.split()[-1].capitalize()} | Requests | Input, all | Output |", "|---|---:|---:|---:|"]
    for k in sorted(groups):
        t = tally(groups[k])
        out.append(f"| {k} | {f(t['n'])} | {f(t['all'])} | {f(t['output'])} |")
    return out + [""]


lines += table("By day", lambda r: r["timestamp"][:10] or "?")
lines += table("By agent", lambda r: r["agent"])
lines += table("By model", lambda r: r["model"])
lines += table("By transcript", lambda r: f"`{r['transcript']}`")

with open(OUT, "w", encoding="utf-8") as out:
    out.write("\n".join(lines))
print(f"{OUT}: {f(total['n'])} requests, {f(total['all'] + total['output'])} tokens")
