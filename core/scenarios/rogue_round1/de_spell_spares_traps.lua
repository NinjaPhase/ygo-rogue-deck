scenario {
  name = "Round 1: De-Spell reveals a set Trap, destroys a set Spell",
  desc = "Yugi's De-Spell on Tristan's set Castle Walls: a Trap, so it stays. "
    .. "His second De-Spell on the set Hinotama destroys it.",
  p0 = { hand = { "De-Spell", "De-Spell" } },
  p1 = { lp = 3000, spell_traps = { { "Castle Walls" }, { "Hinotama" } } },
}
activate("De-Spell", { st(1, 0) })
pass_until(0, "Idle")
shot "Castle Walls revealed"
expect_card(st(1, 0), "Castle Walls")
expect(grave(0):count "De-Spell" == 1, "the first De-Spell resolved")
activate("De-Spell", { st(1, 1) })
pass_until(0, "Idle")
shot "Hinotama destroyed"
expect(grave(1):has "Hinotama", "the set Spell was destroyed")
expect_card(st(1, 0), "Castle Walls")
