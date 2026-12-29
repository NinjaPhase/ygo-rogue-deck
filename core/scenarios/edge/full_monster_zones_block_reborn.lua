scenario {
  name = "Full Monster Zones: no Monster Reborn, but Polymerization with a field material",
  desc = "With all 5 Monster Zones used, Monster Reborn can't be activated. Polymerization can, when a material on the field frees its zone.",
  p0 = {
    hand = { "Monster Reborn", "Polymerization", "Gaia The Fierce Knight" },
    monsters = { { "Silver Fang" }, { "Silver Fang" }, { "Silver Fang" }, { "Silver Fang" }, { "Curse of Dragon" } },
    grave = { "Celtic Guardian" },
    extra = { "Gaia the Dragon Champion" },
  },
}
expect_cannot("activate", "Monster Reborn")
expect_can("activate", "Polymerization")
shot "zones full"
activate "Polymerization"
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
pass_until(0, "Idle")
shot "fused"
local found = false
for z = 0, 4 do
  if name_at(mon(0, z)) == "Gaia the Dragon Champion" then found = true end
end
expect(found, "Gaia the Dragon Champion is on the field")
expect(grave(0):has "Curse of Dragon", "the field material went to the GY")
