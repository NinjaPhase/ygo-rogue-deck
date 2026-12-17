scenario {
  name = "Full Spell & Trap Zones",
  desc = "With 5 set cards, a Spell in hand can't be activated or set, but a Field Spell still can (its own zone), and a set Spell can be activated.",
  p0 = {
    hand = { "Pot of Greed", "Yami" },
    spell_traps = { { "Trap Hole" }, { "Trap Hole" }, { "Trap Hole" }, { "Trap Hole" }, { "Dark Hole" } },
  },
  p1 = { monsters = { { "Celtic Guardian" } } },
}
shot "zones full"
expect_cannot("activate", "Pot of Greed")
expect_cannot("set_spell", "Pot of Greed")
expect_can("activate", st(0, 4))
activate "Yami"
pass_until(0, "Idle")
expect_card(field_zone(0), "Yami", "Yami is in the Field Zone")
activate(st(0, 4))
pass_until(0, "Idle")
shot "after Dark Hole"
expect(grave(1):has "Celtic Guardian", "Dark Hole resolved")
