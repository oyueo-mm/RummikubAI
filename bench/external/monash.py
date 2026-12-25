"""Runs the network of github.com/MonashDeepNeuron/Rummikub-Simulation-with-RL for `core/src/bin/versus.rs`.

Usage: python monash.py REPO    (needs torch and ortools). Its move generator, network and weights
(checkpoint_36.pth) are used unchanged but for `combinations` below, with the settings of its own evaluation in main.py,
except that it never plays a random move on purpose (there: 5%).
"""
import contextlib
import json
import os
import sys

repo = os.path.abspath(sys.argv[1])
sys.path.insert(0, repo)
out = sys.stdout
with contextlib.redirect_stdout(sys.stderr):
    import numpy as np
    import torch
    from agent import ACAgent
    from Rummikub_env import Color, RummikubAction, Tile, TileSet, TileType
    import Rummikub_ILP_Action_Generator as generator
    from Rummikub_ILP_Action_Generator import ActionGenerator, SolverMode
torch.set_num_threads(1)


def disjoint(items, size, start=0, used=frozenset()):
    """itertools.combinations, but without the choices of sets that share a tile.

    Its generator goes through every choice and skips those, which with two jokers takes hours.
    The moves it finds, and their order, stay the same.
    """
    if not size:
        yield ()
        return
    for i in range(start, len(items)):
        ids = frozenset(t.tile_id for t in items[i].tiles) if isinstance(items[i], TileSet) else frozenset()
        if not ids & used:
            for rest in disjoint(items, size - 1, i + 1, used | ids):
                yield (items[i], *rest)


generator.combinations = disjoint
agent = ACAgent(use_gpu=False, exploration_prob=0.0)
agent.load(os.path.join(repo, "checkpoint_36.pth"))
moves = ActionGenerator(mode=SolverMode.HYBRID, max_ilp_calls=20, max_window_size=2, timeout_seconds=10.0)
kind = lambda t: 52 if t.tile_type == TileType.JOKER else t.color.value * 13 + t.number - 1


def tile(t, i):
    return Tile(None, None, TileType.JOKER, i) if t == 52 else Tile(Color(t // 13), t % 13 + 1, TileType.NORMAL, i)


def tile_set(m, ids):
    natural = [t for t in m if t != 52]
    group = len({t % 13 for t in natural}) == 1 and (len(natural) > 1 or m[0] != 52)
    return TileSet([tile(t, next(ids)) for t in m], "group" if group else "run")


for line in sys.stdin:
    q = json.loads(line)
    if q["new"]:
        agent.reset_hidden()
        np.random.seed(q["seed"] % 2**32)
        torch.manual_seed(q["seed"])
    ids = iter(range(106))
    table = [tile_set(m, ids) for m in q["melds"]]
    hand = [tile(t, next(ids)) for t, n in enumerate(q["hand"]) for _ in range(n)]
    state = {"my_hand": hand, "table": table, "opponent_tile_count": q["opp_n"], "pool_size": q["bag_n"],
             "current_player": 0, "has_melded": [q["opened"], q["opp_opened"]]}
    with contextlib.redirect_stdout(sys.stderr):
        actions = moves.generate_all_legal_actions(hand, table, q["opened"], q["bag_n"])
        # As in its environment: drawing is one of the actions only while there are tiles to draw.
        if q["bag_n"]:
            actions.append(RummikubAction(action_type="draw"))
        agent.observe(state, actions)  # its evaluation shows every new state to the network's memory first
        a = agent.select_action(state, actions)[0]
    if a.action_type == "draw":
        print("D", file=out, flush=True)
        continue
    sets = a.sets if a.action_type == "initial_meld" else a.table_config
    print("P " + "|".join(" ".join(str(kind(t)) for t in s.tiles) for s in sets), file=out, flush=True)
