"""Tests of transcript_times.py on made-up transcripts. Usage: python -I test_transcript_times.py"""
import datetime as dt, json, os, subprocess, sys, tempfile, unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "transcript_times.py")
S = ".github/scripts/"
CALLS = [
    "bash " + S + "check.sh",                                             # full
    "cd x && bash " + S + "check.sh --workspace --on build",              # full, --workspace
    "bash " + S + "check.sh -p kiln-core",                                # -p
    "bash " + S + "check.sh --steps fmt,clippy",                          # no test step
    "bash " + S + "check.sh -- e2e::name",                                # nextest arguments
    "bash " + S + "check.sh --workspace --steps test,doctest 2>&1 | tail -5",  # full, --workspace
    "bash " + S + "merge-batch.sh a:title",
    "bash " + S + "bless.sh",
    "rtk read " + S + "check.sh",                                         # a read, not a run
    "bash " + S + "tests/merge-batch.sh",                                 # the script's own tests
]


def transcript(root, name, start, mark, commands):
    d = os.path.join(root, "session1", "subagents")
    os.makedirs(d, exist_ok=True)
    t0 = dt.datetime.fromisoformat(start + "+00:00")
    at = lambda s: (t0 + dt.timedelta(seconds=s)).isoformat()
    lines = [dict(timestamp=at(0), type="user", message=dict(content=mark))]
    for i, cmd in enumerate(commands):
        use = dict(type="tool_use", id=f"t{i}", name="Bash", input=dict(command=cmd))
        lines.append(dict(timestamp=at(100 * i + 10), type="assistant", message=dict(content=[use])))
        res = dict(type="tool_result", tool_use_id=f"t{i}", content="ok")
        lines.append(dict(timestamp=at(100 * i + 70), type="user", message=dict(content=[res])))
    with open(os.path.join(d, name + ".jsonl"), "w", encoding="utf-8") as f:
        f.write("".join(json.dumps(x) + "\n" for x in lines))
    with open(os.path.join(d, name + ".meta.json"), "w", encoding="utf-8") as f:
        json.dump(dict(agentType="builder"), f)


def run(*args):
    p = subprocess.run([sys.executable, "-I", SCRIPT, *args], capture_output=True, text=True)
    assert p.returncode == 0, p.stderr[-600:]
    return p.stdout.splitlines()


def calls_of(out, kind):
    return next((l.split(" | ")[-1] for l in out if l.startswith(kind + " | ")), None)


class Options(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        transcript(self.root, "agent-old", "2026-12-25T17:00:00", "cards-bars", ["cargo clippy"])
        transcript(self.root, "agent-new", "2026-12-26T09:00:00", "app-split", CALLS)

    def tearDown(self):
        self.tmp.cleanup()

    def test_defaults_are_the_earlier_run(self):
        out = run(self.root)
        self.assertIn("agents 1 {'builder': 1} excluded roles {}", out)
        self.assertEqual(calls_of(out, "clippy"), "1")
        self.assertFalse([l for l in out if l.startswith("check.sh full runs")])

    def test_start_end_mark(self):
        out = run(self.root, "--start", "2026-12-26T08:00", "--end", "2026-12-26T10:00", "--mark", "app-split")
        self.assertIn("agents 1 {'builder': 1} excluded roles {}", out)
        self.assertEqual(calls_of(out, "check.sh"), "6")
        self.assertEqual(calls_of(out, "merge-batch.sh"), "1")
        self.assertEqual(calls_of(out, "bless.sh"), "1")
        self.assertIn("check.sh full runs 3 with --workspace 2 per role {'builder': 3}", out)
        # 8 of 10 one-minute calls are checks
        self.assertTrue([l for l in out if l.startswith("all checks 8.0 ")], out)

    def test_naming_check_sh_is_not_running_it(self):
        named = [
            "rtk read " + S + "bless.sh " + S + "check.sh",        # "sh " ends the first path
            'rtk grep -n -E "x|CI=" ' + S + "check.sh",            # a quoted pattern with | and =
        ]
        os.remove(os.path.join(self.root, "session1", "subagents", "agent-new.jsonl"))
        for command in named:
            with self.subTest(command=command):
                transcript(self.root, "agent-names", "2026-12-26T09:00:00", "app-split", [command])
                out = run(self.root, "--start", "2026-12-26T08:00", "--end", "2026-12-26T10:00", "--mark", "app-split")
                self.assertIn("agents 1 {'builder': 1} excluded roles {}", out)
                self.assertEqual(calls_of(out, "check.sh"), None)

    def test_end_cuts_off(self):
        out = run(self.root, "--start", "2026-12-25T00:00", "--end", "2026-12-25T23:00", "--mark", "cards-bars")
        self.assertEqual(calls_of(out, "check.sh"), None)


if __name__ == "__main__":
    unittest.main()
