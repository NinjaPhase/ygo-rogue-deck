-- Activated from the hand: a Normal Spell lands in its zone first, a
-- Quick-Play Spell activates straight from the hand, and a monster discarded
-- for its effect (Thunder Dragon) activates, then goes on to the GY.
scenario {
  name = "Cards activated from the hand",
  desc = "Spells and monsters activated from the hand",
  p0 = {
    hand = { "Pot of Greed", "Mystical Space Typhoon", "Kuriboh", "Thunder Dragon" },
    deck = { "Thunder Dragon", "Mystical Elf", "Mystical Elf", "Mystical Elf", "Thunder Dragon", "Mystical Elf", "Mystical Elf", "Mystical Elf", "Mystical Elf" },
    monsters = { { "Summoned Skull", zone = 1 } },
  },
  p1 = {
    hand = { "Sangan", "Kuriboh", "Mystical Elf" },
    monsters = { { "Kuriboh", zone = 1 } },
    spell_traps = { { "Trap Hole", zone = 2 } },
  },
}
local function film(name, n)
  for i = 1, n do shot(name .. " " .. i, { settle = false, ms = 90 }) end
end
activate("Pot of Greed")
film("pot", 20)
pass_until(0, "Idle")
activate("Mystical Space Typhoon", { st(1, 2) })
film("mst", 18)
pass_until(0, "Idle")
activate("Thunder Dragon")
film("thunder", 24)
