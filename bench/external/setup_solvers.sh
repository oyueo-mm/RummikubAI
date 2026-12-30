#!/bin/sh
# Round 10: solvers that only find the best move of one turn (move_solvers.py), at the commits of README.md, in $EXT and $TOOLS.
# Ubuntu 24.04, as root. Haskell comes from Ubuntu; the four libraries it lacks come from hackage.haskell.org.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$EXT" "$TOOLS/hs"
while read -r repo commit; do
  d=$EXT/$(echo "$repo" | tr / _); git clone -q "https://github.com/$repo" "$d"; git -C "$d" -c advice.detachedHead=false checkout -q "$commit"
done <<L
gregorias/rummikubsolver af2d04c
nachogoro/RummySolver dd2d5de
Ollie-Hooper/RummikubSolver cd74abc
rostskadat/rummikub 4160b92
L
apt-get install -y -q ghc cabal-install libglpk-dev libboost-program-options-dev libboost-filesystem-dev python3-venv cmake g++ \
  libghc-unordered-containers-dev libghc-extra-dev libghc-aeson-dev libghc-cassava-dev libghc-persistent-dev libghc-quickcheck2-dev libghc-hashable-dev libghc-random-dev
python3 -m venv "$TOOLS/solvers"
"$TOOLS/solvers/bin/pip" -q install cvxpy==1.10.0 cvxopt==1.3.3 numpy==2.6.0 emoji==2.16.0 textual==8.2.8
python3 "$here/rummy_solver_patch.py" "$EXT/nachogoro_RummySolver"
cmake -S "$EXT/nachogoro_RummySolver" -B "$EXT/nachogoro_RummySolver/bin" -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS="-include cstdint -include algorithm -include iterator"
make -C "$EXT/nachogoro_RummySolver/bin"
# It gives tiles of the hand no lower bound, so its answer may take a tile off the table. Zero is the bound its paper has.
sed -i 's/varLeq (0, fromEnum t) (tileCount t rackArg)/(if tileCount t rackArg == 0 then varEq (0, fromEnum t) 0 else varBds (0, fromEnum t) 0 (tileCount t rackArg))/; s/^  varBds,$/  varBds, varEq,/' "$EXT/gregorias_rummikubsolver/src/Solver.hs"
cd "$TOOLS/hs"
cp "$here/gregorias/Main.hs" "$here/gregorias/gregorias.cabal" .
ln -sfn "$EXT/gregorias_rummikubsolver/src" src
while read -r p sum; do
  curl -sfL -o "$p.tgz" "https://hackage.haskell.org/package/$p/$p.tar.gz"; echo "$sum  $p.tgz" | sha256sum -c -; tar xzf "$p.tgz"
done <<L
glpk-hs-0.8 17839f9791d5b768ba5ffa2b6e28eaeb248857ee36b95a336bea303a932bae7e
gasp-1.3.0.0 0f9e7c6846b585eafb00242feb1295139257eccd6a8d0e6c98bed523eb501636
closed-0.2.1.0 fbf5d6803818c6d99318c3b7225c940300340a8625bbfd6d14720d02e128fe94
relude-1.2.1.0 784f745bfa6bc008189c8d2af62a59e1a466b429f85d6427f6e25bf38545d725
L
printf 'packages: . relude-1.2.1.0 glpk-hs-0.8 gasp-1.3.0.0 closed-0.2.1.0\nactive-repositories: :none\ntests: False\n' > cabal.project
echo "remote-repo-cache: $TOOLS/hs/cache" > cabal.cfg
CABAL_CONFIG=$TOOLS/hs/cabal.cfg cabal build --offline gregorias
cp "$(find dist-newstyle -name gregorias -type f -perm -1)" "$TOOLS/gregorias"
