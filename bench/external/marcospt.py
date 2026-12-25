"""Runs a player of github.com/MarcosPTProenca/rummikub for `core/src/bin/versus.rs`.

Usage: python marcospt.py REPO SPEC    SPEC is a strategy or network its web page offers
(poupar_descarta, rede_curriculo, ...) or pimc:WORLDS:CANDIDATES, its Monte Carlo search.
Its code is used unchanged. The tiles a player cannot see are dealt here at random.
"""
import json
import os
import random
import sys

repo, spec = os.path.abspath(sys.argv[1]), sys.argv[2]
sys.path.insert(0, repo)
os.chdir(repo)
from src.estrategias.pimc import PIMC  # noqa: E402
from src.humano.mesa import _politica  # noqa: E402
from src.jogo.combinacao import Combinacao  # noqa: E402
from src.jogo.jogo import Jogo  # noqa: E402

COLORS = ["azul", "vermelho", "verde", "amarelo"]
kind = lambda p: 52 if p.cor == "coringa" else COLORS.index(p.cor) * 13 + p.numero - 1
for line in sys.stdin:
    q = json.loads(line)
    me = q["seat"]
    if q["new"]:
        rng = random.Random(q["seed"])
        if spec.startswith("pimc:"):
            worlds, candidates = map(int, spec.split(":")[1:])
            player = PIMC(rng, worlds, candidates)
        else:
            player = _politica(spec, rng)
    game = Jogo(semente=0)
    tiles = [p for j in game.jogadores for p in j.mao] + game.monte
    boxes = [[] for _ in range(53)]
    for p in sorted(tiles, key=lambda p: int(p.id)):
        boxes[kind(p)].append(p)
    game.mesa = [Combinacao(pecas=[boxes[t].pop() for t in m]) for m in q["melds"]]
    hand = [boxes[t].pop() for t, n in enumerate(q["hand"]) for _ in range(n)]
    unseen = [p for b in boxes for p in b]
    random.Random(q["seed"] * 1000 + q["turn"]).shuffle(unseen)
    mine, theirs = game.jogadores[me], game.jogadores[1 - me]
    mine.mao, mine.abriu = hand, q["opened"]
    theirs.mao, theirs.abriu = unseen[:q["opp_n"]], q["opp_opened"]
    game.monte = unseen[q["opp_n"]:]
    assert len(game.monte) == q["bag_n"]
    game.indice_jogador_atual, game.passagens_consecutivas = me, q["passes"]

    a = player(game, game.listar_acoes_validas())
    if a["tipo"] == "comprar":
        print("D", flush=True)
        continue
    old = [[p.id for p in c.pecas] for c in game.mesa]
    melds = old + [a["ids_pecas"]] if a["tipo"] == "baixar" else a["combinacoes"]
    by_id, held = {p.id: kind(p) for p in tiles}, {p.id for p in hand}
    if not q["opened"]:
        melds = [m for m in melds if held.issuperset(m)]
    print("P " + "|".join(" ".join(str(by_id[i]) for i in m) for m in melds), flush=True)
