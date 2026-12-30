-- | Feeds positions to the unchanged Solver module of github.com/gregorias/rummikubsolver, without its web and text screens.
-- In: 53 table counts and 53 rack counts on one line. Out: the melds of its solution, @1 2 3|14 27 40@, or an empty line.
module Main (main) where

import Game.Core (Tile)
import Game.Set qualified as Set
import Game.TileCountArray (TileCountArray, addCount, empty)
import Relude hiding (empty)
import Solver (solveTableAndRack)
import System.IO (isEOF)

counts :: [Int] -> TileCountArray
counts ns = foldl' (\a (t, n) -> either error id (addCount n t a)) empty [(toEnum i :: Tile, n) | (i, n) <- zip [0 ..] ns, n > 0]

main :: IO ()
main = hSetBuffering stdout LineBuffering >> loop
 where
  loop = isEOF >>= \end -> unless end $ do
    (t, r) <- splitAt 53 . mapMaybe (readMaybe . toString) . words <$> getLine
    solution <- solveTableAndRack (counts t) (counts r)
    putTextLn $ maybe "" (mconcat . intersperse "|" . map meld . fst) solution
    loop
  meld = unwords . map (show . fromEnum) . Set.toTiles
