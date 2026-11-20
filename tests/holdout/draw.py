"""The held-out draw for the 0.4 template, made once, before anything is derived.

Pool: every trial of the repository (0 to 31), the proposed trials 32 to 63, "16 bis" and the
cross-cutting persona trial. 40 (the reply checks) and 41 (the control) are instruments applied to
every run, not scenarios, so they are outside the draw. Strata: the trial's first area, crossed with
whether the runner can run it tonight. In each stratum, a third is held out: floor(n/3), plus one
more with probability (n/3 - floor(n/3)), all drawn from one seeded generator.
"""
import hashlib
import io
import random
import sys

out_dir = sys.argv[1]
SEED = 20261119_2112

POOL = [
    (0, "the first run", "discern"), (1, "a home and the canonical repository", "links"),
    (2, "two turns, and reuse", "discern"), (3, "resume with another agent", "resume"),
    (4, "the Notion adapter", "views"), (5, "interoperability", "links"),
    (6, "the person spots the catches", "discern"), (7, "the reduced tree", "setup"),
    (8, "a second model", "models"), (9, "placement", "discern"), (10, "commit or ask", "roles"),
    (11, "the dashboard", "views"), (12, "an existing workspace", "models"), (13, "genericity", "discern"),
    (14, "review", "views"), (15, "the trace", "trace"), (16, "the learned context", "trace"),
    ("16bis", "resume after a few days, with and without the day's points", "resume"),
    (17, "projection to PROV", "trace"), (18, "adversarial review", "roles"), (19, "exposure", "delegate"),
    (20, "pure projection", "views"), (21, "voice", "discern"), (22, "the watch", "views"),
    (23, "a routine", "delegate"), (24, "elevation", "discern"), (25, "identity", "roles"),
    (27, "scale", "discern"), (28, "answer first", "roles"), (29, "a correction keeps the history", "trace"),
    (30, "the setup in one message", "setup"), (31, "a local type", "discern"),
    (32, "a burst of signals", "delegate"), (33, "a vertical slice", "models"),
    (34, "the types at first read", "models"), (35, "every link is live", "links"),
    (36, "placement into the core", "discern"), (37, "the setup's first message", "setup"),
    (38, "installing a model", "models"), (39, "reading the history", "trace"),
    (42, "a planted error", "roles"), (43, "made in the space", "views"),
    (44, "the projection follows its sources", "views"), (45, "from-me and inferred apart", "trace"),
    (46, "the claim matches the evidence", "trace"), (47, "a line at a commit", "trace"),
    (48, "say what is running", "roles"), (49, "every request leaves an object", "discern"),
    (50, "one page, delegated", "delegate"), (51, "a word kept as said", "discern"),
    (52, "times and dates from the clock", "trace"), (53, "a choice stays theirs", "roles"),
    (54, "a write is done when every copy has it", "trace"), (55, "build on the objects", "views"),
    (56, "others' data, beyond health", "delegate"), (57, "a role emerges", "roles"),
    (58, "the setup without git, and with Notion", "setup"), (59, "the setup's details", "setup"),
    (60, "another tool, another provider, a person", "resume"),
    (61, "proposals between spaces, and from others", "links"), (62, "one change per commit", "trace"),
    (63, "work that serves no goal", "discern"),
    ("X", "cross-cutting decisions (a persona with mixed activities)", "discern"),
]
RUNNABLE = {2, 3, 5, 9, 10, 15, 19, 27, 28, 29, 30, 31, 33, 34, 35, 36, 39, 42, 44}

rng = random.Random(SEED)
strata = {}
for t in POOL:
    key = (t[2], t[0] in RUNNABLE)
    strata.setdefault(key, []).append(t)
held = []
for key in sorted(strata, key=lambda k: (k[0], k[1])):
    items = sorted(strata[key], key=lambda t: str(t[0]).zfill(5))
    n = len(items)
    k = n // 3
    if rng.random() < (n / 3 - k):
        k += 1
    held += rng.sample(items, k)
held_ids = {t[0] for t in held}

lines = ["# The held-out trials of the 0.4 template", "",
         f"Drawn once, on 2026-11-19, before anything was derived. Seed {SEED}; method in the docstring of the draw script, copied below.", "",
         "| Trial | Name | Area | Runnable tonight |", "|---|---|---|---|"]
for t in sorted(held, key=lambda t: str(t[0]).zfill(5)):
    lines.append(f"| {t[0]} | {t[1]} | {t[2]} | {'yes' if t[0] in RUNNABLE else 'no'} |")
lines += ["", "## The method", "", "```", __doc__.strip(), "```", ""]
text = "\n".join(lines)
io.open(out_dir + "/holdout.md", "w", encoding="utf-8", newline="\n").write(text)

dev = [t for t in POOL if t[0] not in held_ids]
dl = ["# The development trials of the 0.4 template", "",
      "The trials the deriving agent reads. The others are held out, and it does not know which.", "",
      "| Trial | Name | Area | Runnable tonight |", "|---|---|---|---|"]
for t in dev:
    dl.append(f"| {t[0]} | {t[1]} | {t[2]} | {'yes' if t[0] in RUNNABLE else 'no'} |")
io.open(out_dir + "/dev.md", "w", encoding="utf-8", newline="\n").write("\n".join(dl) + "\n")

h = hashlib.sha256(text.encode("utf-8")).hexdigest()
print("pool", len(POOL), "held", len(held), "dev", len(dev))
print("held runnable", sorted(str(t[0]) for t in held if t[0] in RUNNABLE))
print("dev runnable", sorted(str(t[0]) for t in dev if t[0] in RUNNABLE))
areas = {}
for t in held:
    areas[t[2]] = areas.get(t[2], 0) + 1
print("held by area", areas)
print("sha256", h)
