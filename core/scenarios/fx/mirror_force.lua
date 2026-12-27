-- Mirror Force: its light reaches every attacking monster; the one in
-- Defense Position stands.
scenario {
  name = "mirror_force",
  desc = "the opponent's Mirror Force destroys two of your monsters",
  p0 = { monsters = { { "Celtic Guardian", zone = 1 }, { "Summoned Skull", zone = 3 }, { "Mystical Elf", "def", zone = 4 } } },
  p1 = { monsters = { { "Vorse Raider", zone = 2 } }, spell_traps = { { "Mirror Force", zone = 1 } } },
}
phase "Battle"
attack(3, 2)
pass_until(1, "Window")
activate("Mirror Force")
local at = 0
for _, t in ipairs { 1500, 1750, 1850, 1950, 2050, 2200, 2400, 2700 } do
  shot("light " .. t, { settle = false, ms = t - at })
  at = t
end
shot "after"
expect_card(mon(0, 1), nil)
expect_card(mon(0, 4), "Mystical Elf")
