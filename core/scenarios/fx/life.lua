-- Effect damage (Fireballs) and LP gained (Stream): to the opponent, to
-- both at once, to you, and a cost (only a number).
scenario {
  name = "life",
  desc = "effect damage, LP gained, and LP paid",
  p0 = {
    lp = 4000,
    hand = { "Hinotama", "Dian Keto the Cure Master", "Final Flame", "Tremendous Fire", "Premature Burial" },
    monsters = { { "Fire Princess", zone = 1 } },
    grave = { "Summoned Skull" },
  },
  p1 = {
    monsters = { { "Vorse Raider", zone = 1 } },
    spell_traps = { { "Ring of Destruction", zone = 3 } },
  },
}
local function film(name, n)
  while prompt().detail:find("cause: Chain") do settle() pass() end
  for i = 1, n do shot(name .. " " .. i, { settle = false, ms = 90 }) end
  pass_until(0, "Idle")
end
activate("Hinotama")
film("hinotama", 26)
expect_lp(4000, 7500)
activate("Dian Keto the Cure Master")
film("keto", 40)
expect_lp(5000, 7000)
activate("Tremendous Fire")
film("tremendous", 28)
expect_lp(4500, 6000)
activate("Premature Burial", { gy(0, 0) })
pass_until(1, "Window")
shot("cost", { settle = false, ms = 300 })
activate("Ring of Destruction")
if prompt().kind == "ChooseTargets" then choose({ mon(0, 1) }) end
film("ring", 44)
expect_lp(2400, 4700)
