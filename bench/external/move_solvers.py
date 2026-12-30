"""Plays solvers that only answer "what can I put down now?" as opponents for `core/src/bin/versus.rs`.

Usage: python move_solvers.py NAME PATH [OPTION]
  gregorias BINARY            the Solver of gregorias/rummikubsolver, built from gregorias/ next to this file
  ollie REPO tiles|value      Ollie-Hooper/RummikubSolver, most tiles or most points
  nachogoro BINARY SECONDS    nachogoro/RummySolver after rummy_solver_patch.py
  rostskadat REPO STRATEGY    the computer player of rostskadat/rummikub (all-in is its default)

The solvers choose no strategy, so this file adds the plainest one: every turn put down exactly what the
solver found, and draw when it found nothing. Before the opening the solver sees an empty table, and its
answer is played once it is worth 30. The solver code decides every move; only that check is ours.
"""
import json
import os
import resource
import subprocess
import sys
import tempfile

JOKER = 52
name, path = sys.argv[1], os.path.abspath(sys.argv[2])
option = sys.argv[3] if len(sys.argv) > 3 else None
expand = lambda counts: [t for t, n in enumerate(counts) for _ in range(n)]


def points(meld):
    """What a legal meld is worth in an opening, a joker counting as the tile it stands for."""
    nat = [t for t in meld if t != JOKER]
    n = len(meld)
    if len({t % 13 for t in nat}) == 1 and len(nat) > 1:
        return n * (nat[0] % 13 + 1)
    starts = [s for s in range(1, 15 - n) if all(s <= t % 13 + 1 < s + n for t in nat)]
    run = max((n * (2 * s + n - 1) // 2 for s in starts), default=0)
    return max(run, n * (nat[0] % 13 + 1)) if len(nat) == 1 and n < 5 else run


if name == "gregorias":
    solver = subprocess.Popen([path], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

    def solve(melds, table, hand, opened):
        solver.stdin.write(" ".join(map(str, table + hand)) + "\n")
        line = solver.stdout.readline()
        assert line, "the solver stopped"
        return [[int(t) for t in m.split()] for m in line.strip().split("|") if m]

elif name == "ollie":
    sys.path.insert(0, path)
    from set_generator import SetGenerator
    from solver import RummikubSolver

    generator = SetGenerator()

    base = RummikubSolver(tiles=generator.tiles, sets=generator.sets)

    def solve(melds, table, hand, opened):
        # Its tiles are 1..53 in our order. Its opening mode looks for the most points.
        base.table, base.rack = [t + 1 for t in expand(table)], [t + 1 for t in expand(hand)]
        base.update_arrays()
        value, tiles, sets = base.solve(maximise=option if opened else "value", initial_meld=not opened)
        assert len(tiles) == 53 and len(sets) == len(base.sets)
        return [[t - 1 for t in s] for s, n in zip(base.sets, sets) for _ in range(round(n)) if s]

elif name == "nachogoro":
    letters = "OBKP"
    text = lambda t: "J" if t == JOKER else letters[t // 13] + str(t % 13 + 1)
    parse = lambda s: JOKER if s == "J" else letters.index(s[0]) * 13 + int(s[1:]) - 1
    work = tempfile.mkdtemp()

    def note(what):
        print("RummySolver:", what, file=sys.stderr, flush=True)  # to count how its turns ended
        return []

    def solve(melds, table, hand, opened):
        # With two jokers and one tile it asks "trio or stair?". The referee puts a run in order of value.
        answers = []
        for m in melds:
            if m.count(JOKER) == len(m) - 1:
                i = next(i for i, t in enumerate(m) if t != JOKER)
                start = m[i] % 13 + 1 - i
                answers.append("S" if start >= 1 and start + len(m) - 1 <= 13 else "T")
        with open(work + "/deck", "w") as f:
            f.write("".join(text(t) + "\n" for t in expand(hand)))
        with open(work + "/table", "w") as f:
            f.write("".join(" ".join(map(text, m)) + "\n" for m in melds))
        # Its list of melds can grow past any memory, and it numbers them in 16 bits, so it may crash. Then it draws.
        try:
            out = subprocess.run([path, "--deck", work + "/deck", "--table", work + "/table", "--time_limit", option],
                                 input="\n".join(answers) + "\n", capture_output=True, text=True, timeout=int(option) + 5,
                                 preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_AS, (3 << 30, 3 << 30)))
        except subprocess.TimeoutExpired:
            return note("stuck")
        if out.returncode:
            return note("crash")
        if "Found configuration with score" not in out.stdout:
            return note("nothing" if int(out.stdout.split("Elapsed time: ")[1].split("s")[0]) < int(option) else "nothing in time")
        note("move")
        lines = out.stdout.split("Tiles from player deck:")[1].split("\n")[2:]
        return [[parse(t) for t in l.split()] for l in lines if l.strip()]

elif name == "rostskadat":
    sys.path.insert(0, path)
    from rummikub.controllers import RummikubController
    from rummikub.objects import Tile, TileColor

    class Screen:
        def __getattr__(self, _):
            return lambda *a: None

    colors = list(TileColor)
    tile = lambda t: Tile(True) if t == JOKER else Tile(False, t % 13 + 1, colors[t // 13])
    number = lambda t: JOKER if t.is_joker else colors.index(t.color) * 13 + t.number - 1

    def solve(melds, table, hand, opened):
        # Its own play_turn, which never touches the table. A tile it draws here is thrown away.
        game = RummikubController(Screen(), 2, 0, options={"strategy": option, "sort-table": False, "stop-at-turn": -1})
        game.current_turn = 0
        game.players[0].hand = [tile(t) for t in expand(hand)]
        game.players[0].has_played_initial = opened
        game.pool.append(Tile(True))
        game.play_turn()
        new = [[number(t) for t in m] for m in game.table]
        return new and (melds if opened else []) + new

else:
    sys.exit("unknown solver " + name)

for line in sys.stdin:
    q = json.loads(line)
    opened = q["opened"]
    melds, table = (q["melds"], q["table"]) if opened else ([], [0] * 53)
    answer = solve(melds, table, q["hand"], opened)
    placed = sum(map(len, answer)) - sum(table)
    if placed <= 0 or not opened and sum(map(points, answer)) < 30:
        print("D", flush=True)
    else:
        print("P " + "|".join(" ".join(map(str, m)) for m in answer), flush=True)
