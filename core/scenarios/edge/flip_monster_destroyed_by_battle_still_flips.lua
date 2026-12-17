scenario {
  name = "A flip monster destroyed by battle still uses its flip effect",
  desc = "Summoned Skull attacks a set Man-Eater Bug. Man-Eater is flipped and destroyed by battle, but its flip effect still activates (after damage calculation) and destroys a monster.",
  p0 = { monsters = { { "Summoned Skull" }, { "Celtic Guardian" } } },
  p1 = { monsters = { { "Man-Eater Bug", "set" } } },
}
phase "Battle"
shot "before the attack"
attack(0, 0)
pass_until(1, "ChooseTargets")
shot "Man-Eater picks a target"
choose { mon(0, 0) }
pass_until(0, "Idle")
shot "after"
expect(grave(1):has "Man-Eater Bug", "Man-Eater was destroyed by battle")
expect(grave(0):has "Summoned Skull", "its flip effect destroyed Summoned Skull")
expect_card(mon(0, 1), "Celtic Guardian", "the other monster is untouched")
