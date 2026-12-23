-- Effects that apply with no activation and no chain are shown activating
-- all the same: Des Volstgalph and Skull Invitation as a Spell resolves (once
-- for all the cards sent), then Goblin Fan on a Flip Summon.
scenario {
  name = "applies",
  desc = "effects with no chain show an activation first",
  p0 = {
    hand = { "Heavy Storm", "Card Destruction", "Kuriboh", "Sangan" },
    monsters = { { "Des Volstgalph", zone = 1 }, { "Petit Moth", "set", zone = 3 } },
    deck = { "Kuriboh", "Sangan", "Kuriboh", "Sangan", "Kuriboh", "Sangan", "Mystical Elf", "Mystical Elf" },
  },
  p1 = {
    hand = { "Kuriboh", "Sangan" },
    monsters = { { "Vorse Raider", zone = 1 } },
    spell_traps = { { "Skull Invitation", "up", zone = 2 }, { "Goblin Fan", "up", zone = 3 } },
    deck = { "Kuriboh", "Sangan", "Kuriboh", "Sangan", "Kuriboh", "Sangan", "Mystical Elf", "Mystical Elf" },
  },
}
local function film(name, n)
  while prompt().detail:find("cause: Chain") do settle() pass() end
  for i = 1, n do shot(name .. " " .. i, { settle = false, ms = 140 }) end
  pass_until(0, "Idle")
end
activate("Card Destruction")
film("skull", 56)
flip(3)
film("fan", 24)
expect_card(mon(0, 3), nil)
