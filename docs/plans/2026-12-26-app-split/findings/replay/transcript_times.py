"""Totals of agent time by tool-call kind for a Kiln run (default: that of 2026-12-25). Prints counts only.
Usage: python -I transcript_times.py [transcript project dir] [--start UTC] [--end UTC] [--mark TEXT]..."""
import argparse, collections, datetime as dt, glob, json, os, re, statistics, sys

p = argparse.ArgumentParser()
p.add_argument("root", nargs="?", default=os.path.expanduser("~/.claude/projects/C--Development-kiln"))
p.add_argument("--start", default="2026-12-25T16:00")  # first run commit to 3696dbc, UTC
p.add_argument("--end", default="2026-12-26T04:23")
p.add_argument("--mark", action="append", help="a transcript counts when it holds one of these")
args = p.parse_args()
ROOT, START, END = args.root, args.start, args.end
MARKS = args.mark or ["cards-bars", "run-cards"]
ROLES = ("builder", "reviewer", "fixer", "runner")
CHECKS = ("remote-check all", "remote-check test", "remote-check clippy", "remote-check build",
          "remote-check smoke", "remote-check fmt", "remote-bless", "check.sh", "bless.sh", "merge-batch.sh",
          "nextest/test", "clippy", "cargo build/check/run", "fmt")
# a run of one of the run's own scripts (not a read of it, not its tests), with its arguments
SH = re.compile(r"(?:(?:(?<![\w./-])(?:bash|sh)\s+|\./)[\"']?(?:[^\s\"';|&]*/)?|(?:^|[;&|(\n]\s*)(?:\w+=[^\s\"'|;&]*\s+)*\.github/scripts/)"
                r"(?<!tests/)(check|bless|merge-batch)\.sh[\"']?(?![\w.-])([^;&|<>\n]*)")
RC = re.compile(r"(?:bash\s+|\./)[\"']?[^\s\"';|&]*remote-check\.sh[\"']?[ \t]+([^\s;|&<>]+)[ \t]+([^\s;|&<>]+)([ \t]+(?:build|clippy|fmt|test|smoke|all)\b)?")
STEP = re.compile(r"== (\w+) (PASS|FAIL) exit=\d+ secs=(\d+)")
SLOT = re.compile(r"slot=[1-4] start=(\d\d):(\d\d):(\d\d)")
DONE = re.compile(r"done sha=\w+ exit=(\d+)")


def when(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def kind(name, inp):
    if name in ("Read", "Grep", "Glob"):
        return "search/read"
    if name in ("Edit", "Write", "NotebookEdit"):
        return "edits"
    if name not in ("Bash", "PowerShell"):
        return "report/message/agent" if name in ("SubagentHandback", "SendMessage", "Agent") else "other tool"
    c = inp.get("command", "")
    m = RC.search(c)
    if m:
        return "remote-check " + (m.group(3) or "all").strip()
    if re.search(r"(bash\s+|\./)\S*remote-bless\.sh", c):
        return "remote-bless"
    m = SH.search(c)
    if m:
        return m.group(1) + ".sh"
    if re.search(r"cargo-slot\.ps1", c) and "cargo" in c:
        return "cargo build/check/run"
    for pat, k in ((r"\bcargo\b[^;&|]*\b(nextest|test)\b", "nextest/test"), (r"\bcargo\b[^;&|]*\bclippy\b", "clippy"),
                   (r"\bcargo\b[^;&|]*\b(build|check|run)\b", "cargo build/check/run"), (r"\bcargo\b[^;&|]*\bfmt\b|\brustfmt\b", "fmt")):
        if re.search(pat, c):
            return k
    if re.search(r"(^|[;&|(]\s*|\btimeout \d+ )(sleep|flock|until|while|Start-Sleep|wait)\b|\bflock\b.*\btrue\b", c):
        return "sleeps/waits"
    s = re.sub(r"^\s*(cd\s+\S+\s*(&&|;)\s*)+", "", c)
    if re.match(r"(rtk\s+)?(proxy\s+)?(git|gh)\b", s):
        return "git"
    if re.match(r"(rtk\s+)?(proxy\s+)?(read|grep|rg|ls|find|wc|diff|cat|head|tail|sed|awk|tree)\b", s):
        return "search/read"
    if re.match(r"(rtk\s+)?(proxy\s+)?(ssh|scp)\b", s):
        return "other ssh"
    return "other shell"


def full_run(command):
    """The check.sh calls in a command that are full runs (no -p, no nextest arguments, a test step):
    None if there is none, else whether one of them has --workspace."""
    found = None
    for script, tail in SH.findall(command.replace("\\\n", " ")):
        w = [x.strip("\"'") for x in tail.split()]
        steps = w[w.index("--steps") + 1] if "--steps" in w[:-1] else "fmt,clippy,test"
        if script == "check" and "-p" not in w and "--" not in w and "test" in steps.split(","):
            found = bool(found) or "--workspace" in w
    return found


def text(x):
    if isinstance(x, str):
        return x
    if isinstance(x, list):
        return "\n".join(b.get("text", "") for b in x if isinstance(b, dict))
    return ""


def load(path):
    calls, order, notes, events = {}, [], {}, []
    marked = False
    for line in open(path, encoding="utf-8", errors="replace"):
        marked = marked or any(x in line for x in MARKS)
        j = json.loads(line)
        if "timestamp" not in j:
            continue
        t, typ = when(j["timestamp"]), j.get("type")
        m = j.get("message") if isinstance(j.get("message"), dict) else {}
        content = m.get("content")
        att = j.get("attachment") or {}
        if att.get("forwardedIntent") is not None or "forwardedIntent" in att:
            continue  # earlier user messages copied into the agent at spawn, with their old times
        raw = text(att.get("prompt")) if att.get("type") == "queued_command" else (text(content) if typ == "user" else "")
        if "<task-notification>" in raw:
            for tid in re.findall(r"<(?:task-id|tool-use-id)>([^<]+)<", raw):
                notes.setdefault(tid, t)
        is_result = isinstance(content, list) and any(b.get("type") == "tool_result" for b in content if isinstance(b, dict))
        if typ in ("user", "assistant") or att.get("type") == "queued_command":
            end = typ == "assistant" and m.get("stop_reason") == "end_turn"
            wake = not is_result and typ != "assistant"
            err = bool(j.get("isApiErrorMessage"))
            events.append((t, end, wake, err))
        if isinstance(content, list):
            for b in content:
                if not isinstance(b, dict):
                    continue
                if b.get("type") == "tool_use" and b["id"] not in calls:
                    inp = b.get("input") or {}
                    calls[b["id"]] = dict(id=b["id"], name=b["name"], inp=inp, k=kind(b["name"], inp), a=t, b=None, out="", bg=None, err=False)
                    order.append(b["id"])
                elif b.get("type") == "tool_result" and b.get("tool_use_id") in calls:
                    c = calls[b["tool_use_id"]]
                    c["b"], c["out"], c["err"] = t, text(b.get("content")), bool(b.get("is_error"))
                    r = j.get("toolUseResult")
                    if isinstance(r, dict):
                        c["bg"] = r.get("backgroundTaskId")
    return marked, [calls[i] for i in order], notes, sorted(events)


def analyse(path, role):
    marked, calls, notes, ev = load(path)
    if not ev or not marked or not (START <= dt.datetime.fromtimestamp(ev[0][0], dt.timezone.utc).strftime("%Y-%m-%dT%H:%M") <= END):
        return None
    # idle: from a finished turn (end_turn or report delivered) to the next message that wakes the agent
    ends = [e[0] for e in ev if e[1]] + [c["b"] for c in calls if c["name"] == "SubagentHandback" and c["b"] and not c["err"]]
    idle = []
    for s in ends:
        w = next((e[0] for e in ev if e[2] and e[0] > s + 0.5), None)
        if w:
            idle.append((s, w))
    bg_intervals, unfinished = [], 0
    for c in calls:
        c["full"] = (c["b"] or c["a"]) - c["a"]
        if c["bg"]:
            done = notes.get(c["bg"]) or notes.get(c["id"])
            if done is None:  # killed or no notice: use the last call that names the task
                unfinished += 1
                done = max([d["b"] for d in calls if d is not c and d["b"] and c["bg"] in json.dumps(d["inp"])], default=c["b"])
            c["full"] = done - c["a"]
            bg_intervals.append((c["a"], done, c["k"]))
    first, last = ev[0][0], ev[-1][0]
    cuts = sorted({first, last, *[x for c in calls if c["b"] for x in (c["a"], c["b"])], *[x for i in bg_intervals for x in i[:2]], *[x for i in idle for x in i]})
    cuts = [x for x in cuts if first <= x <= last]
    spent, gaps, waits = collections.Counter(), [], []
    errs = [e[0] for e in ev if e[3]]
    for a, b in zip(cuts, cuts[1:]):
        mid = (a + b) / 2
        fg = [c["k"] for c in calls if c["b"] and c["a"] <= mid < c["b"]]
        bg = [k for s, e, k in bg_intervals if s <= mid < e and k in CHECKS]
        work = [k for k in fg if k != "sleeps/waits"]
        chk = [k for k in work if k in CHECKS]
        if chk:
            k = chk[0]
        elif work:
            k = work[0]
        elif bg:
            k = bg[0]
        elif fg:
            k = fg[0]
        elif any(s <= mid < e for s, e in idle):
            continue  # agent not running
        else:
            k = "model: API error/limit" if any(a <= e <= b + 1 for e in errs) else "model/permission between calls"
            gaps.append(b - a)
        spent[k] += b - a
    return dict(role=role, spent=spent, wall=sum(spent.values()), calls=calls, gaps=gaps, unfinished=unfinished, first=first, last=last)


agents, seen, skipped = [], set(), collections.Counter()
for path in sorted(glob.glob(ROOT + "/*/subagents/**/*.jsonl", recursive=True)):
    meta = path[:-6] + ".meta.json"
    role = json.load(open(meta, encoding="utf-8")).get("agentType", "?") if os.path.exists(meta) else "?"
    if os.path.basename(path) in seen:
        continue
    seen.add(os.path.basename(path))
    if os.path.getmtime(path) < when(START + ":00Z"):
        continue
    r = analyse(path, role)
    if r is None:
        continue
    if role in ROLES:
        r["session"] = os.path.relpath(path, ROOT).replace("\\", "/").split("/")[0][:8]
        agents.append(r)
    else:
        skipped[role] += 1

mn = lambda s: round(s / 60, 1)
med = lambda x: mn(statistics.median(x)) if x else 0
print("agents", len(agents), dict(collections.Counter(a["role"] for a in agents)), "excluded roles", dict(skipped))
print("by session", dict(collections.Counter(a["session"] for a in agents)))
total = collections.Counter()
for a in agents:
    total.update(a["spent"])
wall = sum(total.values())
print(f"total agent-minutes {mn(wall)}")
print("\nrole n median_wall_min sum_wall_min median_in_calls median_between")
for role in ROLES:
    g = [a for a in agents if a["role"] == role]
    btw = [sum(v for k, v in a["spent"].items() if k.startswith("model")) for a in g]
    print(role, len(g), med([a["wall"] for a in g]), mn(sum(a["wall"] for a in g)), med([a["wall"] - b for a, b in zip(g, btw)]), med(btw))
print("\nkind total_min share% " + " ".join("med_" + r for r in ROLES) + " calls")
ncalls = collections.Counter(c["k"] for a in agents for c in a["calls"])
for k, v in total.most_common():
    print(f"{k} | {mn(v)} | {100*v/wall:.1f} | " + " ".join(str(med([a['spent'][k] for a in agents if a['role'] == r])) for r in ROLES) + f" | {ncalls.get(k,'')}")
chk = sum(total[k] for k in CHECKS)
print(f"all checks {mn(chk)} {100*chk/wall:.1f}%")
for r in ROLES:
    g = collections.Counter()
    for a in agents:
        if a["role"] == r:
            g.update(a["spent"])
    w = sum(g.values()) or 1
    print(f"{r}: model {100*sum(v for k,v in g.items() if k.startswith('model'))/w:.0f}% checks {100*sum(g[k] for k in CHECKS)/w:.0f}%")

gaps = sorted((g for a in agents for g in a["gaps"]), reverse=True)
print("\nbetween-call gaps n", len(gaps), "median_s", round(statistics.median(gaps), 1), "longest_min", [mn(g) for g in gaps[:8]])
for lim in (60, 180, 600):
    print(f"gaps>{lim}s n={sum(g > lim for g in gaps)} min={mn(sum(g for g in gaps if g > lim))}")
longest = sorted(((c["full"], c["k"], a["role"], bool(c["bg"])) for a in agents for c in a["calls"]), reverse=True)[:8]
print("longest calls (min, kind, role, background)", [(mn(f), k, r, b) for f, k, r, b in longest])
allc = [c for a in agents for c in a["calls"]]
print("backgrounded", sum(bool(c["bg"]) for c in allc), "of which checks", sum(bool(c["bg"]) and c["k"] in CHECKS for c in allc), "no finishing notice", sum(a["unfinished"] for a in agents), "calls without result", sum(c["b"] is None for c in allc))

# remote-check runs: outcome, step seconds, slot wait
runs, rerun = [], collections.Counter()
for a in agents:
    prev = {}
    for i, c in enumerate(a["calls"]):
        if c["k"] not in CHECKS:
            continue
        out = c["out"]
        if c["bg"]:
            out += "\n".join(d["out"] for d in a["calls"][i + 1:] if c["bg"] in json.dumps(d["inp"]))
        if c["bg"] and RC.search(c["inp"].get("command", "")) and not (STEP.search(out) or DONE.search(out)):
            for d in a["calls"][i + 1:]:  # output redirected elsewhere: first later result showing a verdict
                if d["k"] in CHECKS:
                    break
                if STEP.search(d["out"]) or DONE.search(d["out"]):
                    out += "\n" + d["out"]
                    break
        steps = {s: (v, int(n)) for s, v, n in STEP.findall(out)}
        done = DONE.findall(out)
        if done:
            failed = done[-1] != "0"
        elif steps:
            failed = any(v == "FAIL" for v, _ in steps.values())
        elif c["k"].startswith("remote"):
            failed = True if (c["err"] and not c["bg"]) else None
        else:
            failed = True if c["err"] else (None if c["bg"] else False)
        m = RC.search(c["inp"].get("command", ""))
        key = (m.group(1) if m else "local", c["k"])
        if key in prev:
            rerun["repeat of same check by same agent"] += 1
            if prev[key]:
                rerun["repeat after failure"] += 1
        prev[key] = failed
        rc = dict(c=c, out=out, steps=steps, failed=failed, waited="waiting:" in out, slot=SLOT.search(out)) if m else None
        rerun["check calls"] += 1
        rerun["failed" if failed else ("unknown outcome" if failed is None else "passed")] += 1
        if rc:
            runs.append(rc)
print("\ncheck calls", dict(rerun))
print("remote-check runs", len(runs), dict(collections.Counter(r["c"]["k"] for r in runs)))
print("with slot line", sum(bool(r["slot"]) for r in runs), "printed waiting", sum(r["waited"] for r in runs),
      "lane-busy", sum("waiting: lane" in r["out"] for r in runs), "slots-busy", sum("waiting: all slots" in r["out"] for r in runs))
for s in ("build", "clippy", "fmt", "test", "smoke"):
    v = [r["steps"][s][1] for r in runs if s in r["steps"]]
    if v:
        print(f"step {s}: n={len(v)} median_s={statistics.median(v)} total_min={mn(sum(v))} max_min={mn(max(v))} fail={sum(r['steps'].get(s,('',0))[0]=='FAIL' for r in runs)}")
# queue time = (the build machine slot-start clock - local call time), minus the clock-and-sync offset of runs that did not wait
def lag(r):
    h, m, s = map(int, r["slot"].groups())
    a = dt.datetime.fromtimestamp(r["c"]["a"], dt.timezone.utc)
    return (h * 3600 + m * 60 + s - (a.hour * 3600 + a.minute * 60 + a.second)) % 3600
free = [lag(r) for r in runs if r["slot"] and not r["waited"]]
if free:
    base = statistics.median(free)
    w = [((lag(r) - base + 1800) % 3600) - 1800 for r in runs if r["slot"] and r["waited"]]
    f = [((x - base + 1800) % 3600) - 1800 for x in free]
    print(f"unqueued runs: offset median_s={base} spread_p90_s={sorted(abs(x) for x in f)[int(.9*(len(f)-1))]}")
    print(f"queued runs with slot line n={len(w)} wait_total_min={mn(sum(max(0,x) for x in w))} median_s={statistics.median(w) if w else 0} max_min={mn(max(w, default=0))}")
full = [r["c"]["full"] for r in runs if r["c"]["k"] == "remote-check all"]
print("full set runs", len(full), "median_min", med(full), "max_min", mn(max(full, default=0)),
      "failed", sum(r["failed"] is True for r in runs if r["c"]["k"] == "remote-check all"),
      "unknown", sum(r["failed"] is None for r in runs if r["c"]["k"] == "remote-check all"))
print("full set calls per role", dict(collections.Counter(a["role"] for a in agents for c in a["calls"] if c["k"] == "remote-check all")))
if any(c["k"] == "check.sh" for c in allc):
    f = [(a["role"], full_run(c["inp"].get("command", ""))) for a in agents for c in a["calls"] if c["k"] == "check.sh"]
    f = [(role, ws) for role, ws in f if ws is not None]
    print("check.sh full runs", len(f), "with --workspace", sum(ws for _, ws in f), "per role", dict(collections.Counter(role for role, _ in f)))
w = [c for a in agents for c in a["calls"] if c["k"] == "sleeps/waits"]
print("wait calls", len(w), "raw_min", mn(sum(c["full"] for c in w)), "with flock", sum("flock" in c["inp"].get("command", "") for c in w))
print("run span min", mn(max(a["last"] for a in agents) - min(a["first"] for a in agents)))
heads = collections.Counter()
for c in allc:
    if c["k"] in ("other shell", "other ssh"):
        t = re.sub(r"^\s*(cd\s+\S+\s*(&&|;)\s*)+", "", c["inp"].get("command", "")).split()
        heads[" ".join(os.path.basename(x) for x in t[:2] if not x.startswith(("-", '"', "'")))[:30]] += c["full"]
print("other-shell top (min)", [(k, mn(v)) for k, v in heads.most_common(8)])

whole = [r for r in runs if r["c"]["k"] == "remote-check all" and len(r["steps"]) == 5 and all(v == "PASS" for v, _ in r["steps"].values())]
if whole:
    print("full passing runs with all step lines", len(whole), "median_call_s", round(statistics.median(r["c"]["full"] for r in whole)),
          "median_steps_s", statistics.median(sum(n for _, n in r["steps"].values()) for r in whole),
          "median_residual_s", round(statistics.median(r["c"]["full"] - sum(n for _, n in r["steps"].values()) for r in whole)))
for k in ("nextest/test", "clippy", "cargo build/check/run", "fmt"):
    v = collections.Counter()
    n = collections.Counter()
    for c in allc:
        if c["k"] == k:
            w_ = "ssh" if re.search(r"\bssh\b", c["inp"].get("command", "")) else "no-ssh"
            v[w_] += c["full"]
            n[w_] += 1
    print(k, {x: (n[x], mn(v[x])) for x in v})
print("commands naming cargo-slot.ps1", sum("cargo-slot" in c["inp"].get("command", "") for c in allc))
print("idle excluded min", mn(sum((a["last"] - a["first"]) - a["wall"] for a in agents)))
print("summed call time of check kinds, calls counted to finishing notice", mn(sum(c["full"] for c in allc if c["k"] in CHECKS)))
