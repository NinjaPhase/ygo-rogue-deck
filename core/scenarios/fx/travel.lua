-- Cards between the field, the hands and the piles: sent to the Graveyard
-- (Sink), discarded (Flick and sink), revived (Ankh), back to the hand
-- (Spring), from the Graveyard to the hand, banished (Erased), back to the
-- Deck (Shuffle) and drawn (Arc).
scenario {
  name = "travel",
  desc = "each way a card moves between field, hand, Deck and Graveyard",
  p0 = {
    hand = { "Pot of Greed", "Monster Reborn", "Graceful Charity", "Soul Release", "Card Destruction" },
    monsters = { { "Celtic Guardian", zone = 1 } },
    spell_traps = { { "Compulsory Evacuation Device", zone = 0 } },
    grave = { "Summoned Skull", "Dark Hole", "Kuriboh" },
    deck = { "Sangan", "Mystical Elf", "Raigeki", "Fissure", "Trap Hole", "Giant Soldier of Stone", "La Jinn the Mystical Genie of the Lamp", "Witch of the Black Forest", "Man-Eater Bug" },
  },
  p1 = {
    hand = { "Trap Hole", "Fissure", "Kuriboh" },
    monsters = { { "Vorse Raider", zone = 1 }, { "Summoned Skull", zone = 3 } },
    grave = { "Jinzo", "Sangan" },
    deck = { "Sangan", "Mystical Elf", "Raigeki", "Fissure", "Trap Hole" },
  },
}
local wait = 0
local function during(name, times)
  local at = -wait
  for _, t in ipairs(times) do
    shot(name .. " " .. t, { settle = false, ms = t - at })
    at = t
  end
end
local function resolves(cast)
  wait = cast or 1110
  while prompt().detail:find("cause: Chain") do
    settle()
    wait = 0
    pass()
  end
end
local function done() pass_until(0, "Idle") end

activate("Pot of Greed")
resolves()
during("draw", { 160, 260, 340, 420, 500, 620, 740, 860, 1000, 1200 })
done()
activate("Compulsory Evacuation Device", { mon(1, 1) })
resolves(1430)
during("spring", { 200, 280, 340, 400, 460, 540, 640, 800 })
done()
expect_card(mon(1, 1), nil)
-- The position is chosen first.
activate("Monster Reborn", { gy(1, 0) })
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
wait = 0
during("ankh", { 200, 360, 520, 700, 860, 960, 1080, 1180, 1400 })
done()
activate("Soul Release", { gy(1, 0), gy(0, 0) })
resolves(1430)
during("erase", { 100, 200, 340, 500, 640, 800, 1000 })
done()
activate("Card Destruction")
resolves()
during("discards", { 100, 260, 400, 520, 640, 800, 1000, 1300 })
done()
shot "end"
