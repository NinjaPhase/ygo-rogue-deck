scenario {
  name = "Hand size limit: discard down to 6 when the turn ends",
  p0 = { hand = { "Celtic Guardian", "Silver Fang", "Mystical Elf", "Feral Imp", "Baby Dragon", "Kuriboh", "Dark Hole", "Raigeki" } },
}
shot "8 cards"
end_turn()
-- Over the limit: ending the turn asks which 2 cards go (the player's
-- choice, not the oldest).
expect_eq(turn(), 2, "still turn 2")
expect_eq(prompt().kind, "Pick", "asks for the discard")
shot "discard asked"
choose { hand_ref(0, 2) }
choose { hand_ref(0, 6) }
expect_eq(turn(), 3, "turn")
expect_eq(#hand(0), 6, "hand size")
expect_eq(#grave(0), 2, "cards discarded")
expect(grave(0):has "Mystical Elf", "the first card picked was discarded")
expect(grave(0):has "Dark Hole", "the second card picked was discarded")
expect(hand(0):has "Celtic Guardian", "the oldest card was kept")
expect_event { name = "Discard", player = 0 }
expect_event { name = "Discard", player = 0 }
