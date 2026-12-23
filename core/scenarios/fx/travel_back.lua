-- Cards going back: from the Graveyard to the hand, a search, a monster to
-- the top of the Deck, Set cards to the hands, a hand into the Deck and
-- shuffled, and the top of a Deck to the Graveyard.
scenario {
  name = "travel_back",
  desc = "back to the hand and the Deck, a search, cards sent from the Deck",
  p0 = {
    hand = { "Kuriboh", "The Warrior Returning Alive", "Reinforcement of the Army", "Back to Square One", "Giant Trunade", "Reload" },
    monsters = { { "Needle Worm", "set", zone = 2 } },
    spell_traps = { { "Trap Hole", zone = 0 } },
    grave = { "Summoned Skull", "Dark Hole", "Celtic Guardian" },
    deck = { "Sangan", "Marauding Captain", "Raigeki", "Fissure", "Trap Hole", "Giant Soldier of Stone", "Mystical Elf", "Sangan" },
  },
  p1 = {
    monsters = { { "Vorse Raider", zone = 1 }, { "Summoned Skull", zone = 3 } },
    spell_traps = { { "Trap Hole", zone = 1 }, { "Negate Attack", zone = 3 } },
    grave = { "Jinzo", "Sangan" },
    deck = { "Sangan", "Mystical Elf", "Raigeki", "Fissure", "Trap Hole", "Kuriboh", "Jinzo" },
  },
}
-- Pictures from the effect on, `n` of them (or from its activation, if
-- nothing can be answered with).
local function film(name, n)
  while prompt().detail:find("cause: Chain") do settle() pass() end
  for i = 1, n do shot(name .. " " .. i, { settle = false, ms = 90 }) end
  pass_until(0, "Idle")
end
flip(2)
if prompt().kind == "ChooseTargets" then choose({}) end
film("worm", 14)
activate("The Warrior Returning Alive", { gy(0, 2) })
film("raise", 12)
activate("Reinforcement of the Army")
pass_until(0, "Pick")
for i = 0, 7 do
  if name_at({ player = 0, loc = "deck", idx = i }) == "Marauding Captain" then
    pick({ player = 0, loc = "deck", idx = i })
    break
  end
end
film("search", 12)
-- Kuriboh pays for it.
activate("Back to Square One")
while prompt().detail:find("cause: Chain") do settle() pass() end
if prompt().kind == "ChooseTargets" then choose({ mon(1, 1) }) end
film("square", 14)
activate("Giant Trunade")
film("trunade", 12)
activate("Reload")
film("reload", 36)
