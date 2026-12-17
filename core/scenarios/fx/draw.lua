scenario {
  name = "A drawn card flies from the Deck and the hand slides over",
  desc = "The draw animation: the turn's draw leaves the Deck face down, turns over on the way and lands at the end of the hand.",
  turn = 2,
  active = 1,
  p0 = { hand = { "Celtic Guardian", "Mystical Elf", "Kuriboh" }, deck = { "Blue-Eyes White Dragon", "Silver Fang" } },
}
end_turn()
expect_eq(turn_player(), 0, "our turn")
expect_event { name = "Draw" }
-- The two turn banners play first (about 1.25 s), then the card flies.
shot("drawing 1", { settle = false, ms = 1300 })
for i = 2, 5 do
  shot("drawing " .. i, { settle = false, ms = 70 })
end
shot "drawn"
expect(hand(0):has "Blue-Eyes White Dragon", "drew the top card")
