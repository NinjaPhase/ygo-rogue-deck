scenario {
  name = "Swords of Revealing Light flips a set Man-Eater Bug: its flip effect activates",
  desc = "A monster flipped face-up by a card effect activates its FLIP effect. Man-Eater Bug's controller destroys Celtic Guardian with it.",
  p0 = { hand = { "Swords of Revealing Light" }, monsters = { { "Celtic Guardian" } } },
  p1 = { monsters = { { "Man-Eater Bug", "set" } } },
}
shot "before"
activate "Swords of Revealing Light"
pass_until(1, "ChooseTargets")
shot "Man-Eater picks a target"
choose { mon(0, 0) }
pass_until(0, "Idle")
shot "after"
expect_eq(card(mon(1, 0)).pos, "def", "Man-Eater is face-up")
expect(grave(0):has "Celtic Guardian", "the flip effect destroyed Celtic Guardian")
