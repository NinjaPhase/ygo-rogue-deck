-- Scapegoat's Sheep: one of each colour, in the zones and as it
-- pops; the one Tributed is the one that pops.
scenario {
  name = "tokens",
  desc = "each Sheep Token its colour; the Tributed one pops",
  p0 = { spell_traps = { { "Scapegoat", zone = 0 } }, monsters = { { "Cannon Soldier", zone = 0 } } },
  p1 = { monsters = { { "Vorse Raider", zone = 2 } } },
}
activate("Scapegoat")
pass_until(0, "Idle")
shot "four"
activate("Cannon Soldier", { mon(0, 4) })
for i = 1, 14 do shot("tribute " .. i, { settle = false, ms = 100 }) end
pass_until(0, "Idle")
expect_card(mon(0, 4), nil)
shot "after"
