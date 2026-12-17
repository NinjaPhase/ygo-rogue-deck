scenario {
  name = "Dragon Capture Jar's lock ends when it leaves the field",
  p0 = {
    hand = { "Heavy Storm" },
    monsters = { { "Baby Dragon", "def" } },
    spell_traps = { { "Dragon Capture Jar", "up" } },
  },
}
expect_cannot("change_position", 0)
shot "locked"
activate "Heavy Storm"
pass_until(0, "Idle")
expect(grave(0):has "Dragon Capture Jar", "the Jar was destroyed")
expect_can("change_position", 0)
change_position(0)
shot "free"
expect_eq(card(mon(0, 0)).pos, "atk", "Baby Dragon")
