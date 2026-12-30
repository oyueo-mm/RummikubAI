"""Makes github.com/nachogoro/RummySolver play by our rules and keep its own time limit. Usage: python rummy_solver_patch.py REPO"""
import sys

src = sys.argv[1] + "/src/"


def replace(name, old, new):
    text = open(src + name).read()
    assert text.count(old) == 1, (name, old)
    with open(src + name, "w") as f:
        f.write(text.replace(old, new))


# It allows 12-13-1. Here a run in which a 1 follows a numbered tile is not valid.
replace("PotentialStair.h", "\t\tvirtual void addTile(const Tile& tile);\n", """\t\tvirtual void addTile(const Tile& tile);
		virtual bool isValid() const { return !mWraps && PotentialGroup::isValid(); }
		bool mWraps = false;
""")
replace("PotentialStair.cpp", "\tPotentialGroup::addTile(tile);\n", """	const bool one = (tile.type() == DECK_REGULAR && tile.asDeckRegularTile().number() == 1)
		|| (tile.type() == TABLE_REGULAR && tile.asTableRegularTile().number() == 1);
	for (const auto& t : mTiles)
	{
		if (one && (t.get().type() == DECK_REGULAR || t.get().type() == TABLE_REGULAR)) mWraps = true;
	}
	PotentialGroup::addTile(tile);
""")
# It looks at the clock only between its outermost choices, which can take hours. Now the inner search looks too
# and returns the best move found so far.
replace("ShufflingTools.cpp", "namespace\n{\n", "namespace\n{\n\tboost::optional<std::chrono::steady_clock::time_point> stopAt;\n\n")
replace("ShufflingTools.cpp", "\t\twhile (nextGroup != boost::dynamic_bitset<>::npos)\n",
        "\t\twhile (nextGroup != boost::dynamic_bitset<>::npos\n\t\t\t\t&& (!stopAt || std::chrono::steady_clock::now() < *stopAt))\n")
replace("ShufflingTools.cpp", "\tboost::optional<GroupConfiguration> bestConfig;\n", "\tstopAt = limitPoint;\n\tboost::optional<GroupConfiguration> bestConfig;\n")
# With no possible meld it counts down from 2^64.
replace("ShufflingTools.cpp", "i < allGroups.size() - 1;", "i + 1 < allGroups.size();")
