-- An ace's Fusion Summon (dark): the meteor leaves the vortex. Then the
-- opponent's: aces have their entrance whoever plays them.
scenario {
  name = "An ace is Fusion Summoned: the meteor leaves the vortex",
  desc = "Black Skull Dragon, then the opponent's Mobius the Frost Monarch",
  p0 = {
    hand = { "Polymerization", "Red-Eyes Black Dragon" },
    monsters = { { "Summoned Skull", zone = 1 } },
    extra = { "Black Skull Dragon" },
  },
  p1 = { hand = { "Mobius the Frost Monarch" }, monsters = { { "Mystical Elf", zone = 1 } } },
}
activate("Polymerization")
if prompt().kind == "ChoosePosition" then act('{"ChoosePosition":{"defense":false}}') end
for i = 1, 28 do shot("fusion " .. i, { settle = false, ms = 180 }) end
expect_event { name = "FusionSummon", card = "Black Skull Dragon" }
end_turn()
phase("Main1")
summon("Mobius the Frost Monarch", { 1 })
for i = 1, 20 do shot("theirs " .. i, { settle = false, ms = 180 }) end
expect_card(mon(1, 1), "Mobius the Frost Monarch")
