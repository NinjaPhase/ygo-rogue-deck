-- An ace's Tribute Summon: the cut-in, the Tributes stacked, the meteor out
-- of them and its landing (light). The same ace again skips the cut-in.
scenario {
  name = "An ace is Tribute Summoned: cut-in and meteor",
  desc = "Blue-Eyes White Dragon with two Tributes",
  p0 = {
    hand = { "Blue-Eyes White Dragon", "Trap Hole", "Monster Reborn" },
    monsters = { { "Celtic Guardian", zone = 0 }, { "Silver Fang", zone = 1 } },
    grave = { "Blue-Eyes White Dragon" },
  },
}
summon("Blue-Eyes White Dragon", { 1, 0 })
for i = 1, 20 do shot("tribute " .. i, { settle = false, ms = 180 }) end
expect_card(mon(0, 1), "Blue-Eyes White Dragon")
activate("Monster Reborn", { gy(0, 0) })
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
for i = 1, 15 do shot("reborn " .. i, { settle = false, ms = 180 }) end
