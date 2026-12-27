"""Repeats of a check on the very same commit, step and arguments. Prints counts only.
Lines up to the agent selection are copied from transcript_times.py.
Usage: python -I same_commit.py [transcript project dir]"""
import collections, datetime as dt, glob, json, os, re, statistics, sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/.claude/projects/C--Development-kiln")
START, END = "2026-12-25T16:00", "2026-12-26T04:23"  # first run commit to 3696dbc, UTC
ROLES = ("builder", "reviewer", "fixer", "runner")
CHECKS = ("remote-check all", "remote-check test", "remote-check clippy", "remote-check build",
          "remote-check smoke", "remote-check fmt", "remote-bless", "nextest/test", "clippy", "cargo build/check/run", "fmt")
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
        marked = marked or "cards-bars" in line or "run-cards" in line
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


# ---- same-commit repeats ----
import random, shlex
HDR = re.compile(r"lane=(\S+) branch=(\S+) sha=([0-9a-f]{40}) steps=(\w+)")
ANYSHA = re.compile(r"(?:done sha=|\b\w+ HEAD=)([0-9a-f]{40})")
STEPS = {"all": ("build", "clippy", "fmt", "test", "smoke"), "smoke": ("build", "smoke")}
mn = lambda s: round(s / 60, 1)


def nextest_args(cmd, pos):
    """Arguments after `--`, up to the first unquoted shell operator."""
    q, i = None, pos
    while i < len(cmd):
        ch = cmd[i]
        if q:
            q = None if ch == q else q
        elif ch in "\"'":
            q = ch
        elif ch == "\\":
            i += 1
        elif ch in ";|&<>\n)":
            break
        i += 1
    tail = cmd[pos:i]
    if i < len(cmd) and cmd[i] in "<>":
        tail = re.sub(r"\s[012]$", "", tail)
    try:
        t = shlex.split(tail.replace("\\\n", " "))
    except ValueError:
        t = tail.split()
    return tuple(t[1:]) if t[:1] == ["--"] else ()


def outputs(a, i):
    """The call's own result, then later reads of its background task or redirect file."""
    c = a["calls"][i]
    cmd = c["inp"].get("command", "")
    names = [c["bg"]] if c["bg"] else []
    names += [os.path.basename(p.strip("\"'")) for p in re.findall(r"(?<![0-9&])>>?\s*(\"[^\"]+\"|'[^']+'|[^\s;|&]+)", cmd)]
    names = [n for n in names if n and n != "null" and "$" not in n]
    out = c["out"]
    for d in a["calls"][i + 1:]:
        s = json.dumps(d["inp"])
        if RC.search(d["inp"].get("command", "")) and any(n in d["inp"]["command"] for n in names if n != c["bg"]):
            break  # the file is written again by a later run
        if any(n in s for n in names):
            out += "\n" + d["out"]
    return out


def blocks(out):
    h = list(HDR.finditer(out))
    return [(m.groups(), out[m.start():h[n + 1].start() if n + 1 < len(h) else len(out)]) for n, m in enumerate(h)]


runs = []
for a in agents:
    for i, c in enumerate(a["calls"]):
        cmd = c["inp"].get("command", "") if c["name"] in ("Bash", "PowerShell") else ""
        inv = list(RC.finditer(cmd))
        if not inv:
            continue
        out = outputs(a, i)
        bl = blocks(out)
        for m in inv:
            lane, branch, what = m.group(1), m.group(2).strip("\"'"), (m.group(3) or "all").strip()
            sha, body, how = None, "", None
            for n, ((l, b, s, w), text_) in enumerate(bl):
                if (l, b, w) == (lane, branch, what):
                    sha, body, how = s, text_, "header"
                    del bl[n]
                    break
            if sha is None and len(inv) == 1:
                found = set(ANYSHA.findall(out))
                if len(found) == 1:
                    sha, how = found.pop(), "done/HEAD line"
                body = out if not HDR.search(out) else ""
            steps = {}
            for s, v, n in STEP.findall(body):
                if s in STEPS.get(what, (what,)):
                    steps.setdefault(s, (v, int(n)))
            slot = SLOT.search(body)
            runs.append(dict(a=a, c=c, lane=lane, branch=branch, what=what, sha=sha, how=how, steps=steps,
                             args=nextest_args(cmd, m.end()), start=c["a"], end=c["a"] + c["full"],
                             slot=slot, waited="waiting:" in body, ninv=len(inv)))
runs.sort(key=lambda r: r["start"])
known = [r for r in runs if r["sha"]]
print("remote invocations", len(runs), "sha known", len(known), "sha unknown", len(runs) - len(known), dict(collections.Counter(r["how"] for r in known)))
print("sha-known invocations with no step line", sum(not r["steps"] for r in known), "distinct shas", len({r["sha"] for r in known}))
stepruns = sum(len(r["steps"]) for r in known)
print("step-runs with known sha", stepruns, "step minutes", mn(sum(n for r in known for _, n in r["steps"].values())),
      "| step-runs with unknown sha", sum(len(r["steps"]) for r in runs if not r["sha"]))


def key(r, s):
    return (r["sha"], s, r["args"] if s == "test" else ())


lag = lambda r: ((lambda h, m, s: (h * 3600 + m * 60 + s - (lambda d: d.hour * 3600 + d.minute * 60 + d.second)(dt.datetime.fromtimestamp(r["start"], dt.timezone.utc))) % 3600)(*map(int, r["slot"].groups())))
base = statistics.median([lag(r) for r in runs if r["slot"] and not r["waited"]])
wait = lambda r: max(0, ((lag(r) - base + 1800) % 3600) - 1800) if r["slot"] and r["waited"] else 0

samples = []
for scope in ("same agent", "any agent"):
    cnt, secs = collections.Counter(), collections.Counter()
    per_step = collections.Counter()
    full_skip, part_skip = [], []
    for r in known:
        cls = {}
        for s, (v, n) in r["steps"].items():
            mine = lambda p: scope == "any agent" or p["a"] is r["a"]
            same = [p for p in known if p is not r and mine(p) and s in p["steps"] and key(p, s) == key(r, s) and p["start"] < r["start"]]
            done = [p for p in same if p["end"] <= r["start"]]
            passed = [p for p in done if p["steps"][s][0] == "PASS"]
            if passed:
                k = "1 after PASS"
                cnt["  of those, result now " + v] += 1
                per_step[s] += 1
                if scope == "any agent":
                    samples.append((r, passed[-1], s))
            elif done:
                k = "2 after FAIL only"
                cnt["  after-FAIL rerun, result now " + v] += 1
            elif same:
                k = "overlapping, earlier not finished"
            elif any(p is not r and p["a"] is r["a"] and s in p["steps"] and p["start"] < r["start"] and key(p, s)[1:] == key(r, s)[1:] for p in known):
                k = "3 same agent ran step+args before, only on other sha"
            else:
                k = "first run"
            cls[s] = k
            cnt[k] += 1
            secs[k] += n
        need = STEPS.get(r["what"], (r["what"],))
        skipped = [s for s in need if cls.get(s) == "1 after PASS"]
        if len(skipped) == len(need):
            full_skip.append(r)
        elif skipped:
            part_skip.append(r)
    print(f"\n== scope: {scope}")
    for k in sorted(cnt):
        print(f"{k}: n={cnt[k]}" + (f" step_min={mn(secs[k])}" if k in secs else ""))
    print("after-PASS step-runs by step", dict(per_step))
    print("invocations fully skippable", len(full_skip), "call_min", mn(sum(r["c"]["full"] for r in {r["c"]["id"]: r for r in full_skip}.values())),
          "partly skippable", len(part_skip))
    print("fully skippable: with slot line", sum(bool(r["slot"]) for r in full_skip), "queued", sum(r["waited"] and bool(r["slot"]) for r in full_skip),
          "slot wait_min", mn(sum(wait(r) for r in full_skip)))

# the old figure, call by call: repeat = same (lane, kind) earlier in the same agent
split, total_rep = collections.Counter(), 0
for a in agents:
    prev = set()
    for c in a["calls"]:
        if c["k"] not in CHECKS:
            continue
        m = RC.search(c["inp"].get("command", ""))
        k = (m.group(1) if m else "local", c["k"])
        if k in prev:
            total_rep += 1
            mine = [r for r in runs if r["c"] is c]
            if not m:
                split["local, commit unknown"] += 1
            elif not mine or any(not r["sha"] for r in mine):
                split["remote, sha unknown"] += 1
            elif any(not r["steps"] for r in mine):
                split["remote, sha known, no step line"] += 1
            else:
                flags = []
                for r in mine:
                    for s in STEPS.get(r["what"], (r["what"],)):
                        flags.append(any(p is not r and p["a"] is a and p["end"] <= r["start"] and p["sha"] and s in p["steps"]
                                         and p["steps"][s][0] == "PASS" and key(p, s) == key(r, s) for p in runs))
                split["remote, every requested step already passed on this sha" if all(flags) else
                      "remote, some steps already passed on this sha" if any(flags) else
                      "remote, no requested step had passed on this sha"] += 1
        prev.add(k)
print("\nold repeat figure", total_rep, dict(split))

# full-set calls: remote `all`, or one command that runs both clippy and tests
CARGO = {"clippy": r"\bcargo\b[^;&|\n]*\bclippy\b", "test": r"\bcargo\b[^;&|\n]*\b(nextest run|test)\b"}
full = collections.defaultdict(list)
for a in agents:
    for c in a["calls"]:
        if c["name"] not in ("Bash", "PowerShell") or c["k"] not in CHECKS:
            continue
        cmd = c["inp"].get("command", "")
        inv = [(m.group(3) or "all").strip() for m in RC.finditer(cmd)]
        if "all" in inv:
            full["remote all", a["role"]].append(c)
        elif {"clippy", "test"} <= set(inv):
            full["remote chained", a["role"]].append(c)
        elif not inv and all(re.search(p, cmd) for p in CARGO.values()):
            full["local chained", a["role"]].append(c)
print()
for k in ("remote all", "remote chained", "local chained"):
    print(k, {r: (len(full[k, r]), mn(sum(c["full"] for c in full[k, r]))) for r in ROLES}, "total", sum(len(full[k, r]) for r in ROLES),
          mn(sum(c["full"] for r in ROLES for c in full[k, r])))

# three random after-PASS samples (any agent) with their transcript lines
paths = {}
for p in glob.glob(ROOT + "/*/subagents/**/*.jsonl", recursive=True):
    paths.setdefault(os.path.basename(p), p)


def where(call_id):
    for p in paths.values():
        for n, line in enumerate(open(p, encoding="utf-8", errors="replace"), 1):
            if call_id in line and '"tool_use"' in line:
                return p.replace("\\", "/"), n


random.seed(15)
for r, p, s in random.sample(samples, min(3, len(samples))):
    print("\nsample step", s, "sha", r["sha"][:10], "same agent", r["a"] is p["a"])
    for tag, x in (("earlier", p), ("repeat", r)):
        print(" ", tag, x["a"]["role"], "lane", x["lane"], x["what"], "args", x["args"], x["steps"][s], "call", x["c"]["id"], "%s:L%d" % where(x["c"]["id"]))

# what the sampled transcripts themselves print after each call (the hand check)
SEEN = re.compile(r"sha=[0-9a-f]{40} steps=\w+|done sha=[0-9a-f]{40} exit=\d+|== (?:build|clippy|fmt) (?:PASS|FAIL) exit=\d+ secs=\d+")
random.seed(15)
print("\ntranscript lines of the samples")
for r, p, s in random.sample(samples, min(3, len(samples))):
    for tag, x in (("earlier", p), ("repeat", r)):
        path, n = where(x["c"]["id"])
        for i, line in enumerate(open(path, encoding="utf-8", errors="replace"), 1):
            hit = [h for h in dict.fromkeys(SEEN.findall(line)) if "sha=" in h or h.startswith("== " + s)]
            known_sha = i > n and (any(x["sha"] in h for h in hit) or locals().get("sha_at") == (path, n))
            if i > n and any(x["sha"] in h for h in hit):
                sha_at = (path, n)
            if known_sha and any(h.startswith("== " + s) for h in hit):
                call = json.loads(open(path, encoding="utf-8", errors="replace").readlines()[n - 1])["timestamp"][11:19]
                print(tag, os.path.basename(path), f"call L{n} {call} result L{i} {json.loads(line)['timestamp'][11:19]}", " | ".join(hit))
                break
