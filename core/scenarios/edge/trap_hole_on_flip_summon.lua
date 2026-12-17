scenario {
  name = "Trap Hole answers a Flip Summon",
  desc = "Trap Hole works on Normal and Flip Summons of a monster with 1000 or more ATK.",
  p0 = { monsters = { { "Celtic Guardian", "set" } } },
  p1 = { spell_traps = { { "Trap Hole" } } },
}
flip(0)
pass_until(1)
shot "p1 may answer"
expect_can("activate", "Trap Hole")
activate "Trap Hole"
pass_until(0, "Idle")
shot "after"
expect(grave(0):has "Celtic Guardian", "Trap Hole destroyed the flipped monster")
