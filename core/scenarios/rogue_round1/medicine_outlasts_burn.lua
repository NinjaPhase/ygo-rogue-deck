scenario {
  name = "Round 1: Red Medicine and Goblin's Secret Remedy outlast Sparks",
  desc = "Yugi at 600 LP gains 500 and 600; Tristan's Sparks next turn only takes 200.",
  p0 = { lp = 600, hand = { "Red Medicine", "Goblin's Secret Remedy" } },
  p1 = { hand = { "Sparks" } },
}
activate "Red Medicine"
pass_until(0, "Idle")
activate "Goblin's Secret Remedy"
pass_until(0, "Idle")
expect_lp(1700, 8000)
end_turn()
phase "Main1"
activate "Sparks"
pass_until(1, "Idle")
shot "after Sparks"
expect_lp(1500, 8000)
