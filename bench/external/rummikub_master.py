"""Runs an agent of github.com/ngh3651/rummikub-master for `core/src/bin/versus.rs`.

Usage: python rummikub_master.py REPO SPEC    (SPEC as in its scripts/match.py, e.g. hoarder99
or "value:models/m5.npz?t=24&det=1", the agent its web page plays). Its code is used unchanged.
"""
import json
import os
import sys

repo, spec = sys.argv[1:]
sys.path.insert(0, os.path.join(repo, "src"))
os.chdir(repo)
from rummikub import solver  # noqa: E402
from rummikub.agents import make_agent  # noqa: E402
from rummikub.game import Event, Observation, Rules  # noqa: E402

assert solver.DEFAULT_BACKEND == "rust", "build its rust/ package first"
rules = Rules(num_players=2)
for line in sys.stdin:
    q = json.loads(line)
    me = q["seat"]
    if q["new"]:
        agent, history = make_agent(spec, seed=q["seed"]), []
    history += [Event(e["seat"], e["kind"], tuple(e["tiles"]) if "tiles" in e else None) for e in q["events"]]
    pair = lambda mine, theirs: [mine, theirs] if me == 0 else [theirs, mine]
    obs = Observation(player=me, rules=rules, hand=q["hand"], table=q["table"], melded=pair(q["opened"], q["opp_opened"]),
                      hand_sizes=pair(sum(q["hand"]), q["opp_n"]), pool_size=q["bag_n"], turn=q["turn"] - 1,
                      history=list(history))
    a = agent.act(obs)
    if a.is_draw:
        print("D", flush=True)
        continue
    if q["opened"]:
        sets = solver.arrange([x + y for x, y in zip(q["table"], a.play)])
    else:  # weights of 1 place every tile when that is possible
        sets = solver.solve([0] * 53, a.play, None, min_points=30).arrangement
    print("P " + "|".join(" ".join(str(t) for t, _ in s) for s in sets), flush=True)
