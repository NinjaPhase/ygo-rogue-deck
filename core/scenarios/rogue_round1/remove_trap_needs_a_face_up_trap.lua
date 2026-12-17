scenario {
  name = "Round 1: Remove Trap can't touch a set Castle Walls",
  desc = "Remove Trap only destroys a face-up Trap; Yugi's set Castle Walls is out of its reach.",
  p0 = { hand = { "Remove Trap" } },
  p1 = { lp = 3000, spell_traps = { { "Castle Walls" } } },
}
expect_cannot("activate", "Remove Trap")
shot "nothing to target"
