-- What effects destroy: one monster, a Set card by Mystical Space Typhoon
-- (Twister) and by anything else (Cross cut), a monster with equips from
-- both sides, a Token, then Heavy Storm, Raigeki and Dark Hole.
scenario {
  name = "destroyed",
  desc = "each way a card is destroyed by an effect",
  p0 = {
    hand = { "Fissure", "Mystical Space Typhoon", "Axe of Despair", "Smashing Ground", "Heavy Storm", "Raigeki", "Dark Hole" },
    monsters = { { "Celtic Guardian", zone = 1 } },
    spell_traps = { { "Dust Tornado", zone = 0 }, { "Scapegoat", zone = 1 } },
  },
  p1 = {
    monsters = { { "Kuriboh", zone = 0 }, { "Summoned Skull", zone = 1 }, { "Vorse Raider", zone = 3 }, { "Man-Eater Bug", "set", zone = 4 } },
    spell_traps = { { "Trap Hole", zone = 1 }, { "Magic Jammer", zone = 2 }, { "Negate Attack", zone = 3 }, { "Jar of Greed", zone = 4 } },
  },
}
-- Ms from now till the effect starts.
local wait = 0
local function during(name, times)
  local at = -wait
  for _, t in ipairs(times) do
    shot(name .. " " .. t, { settle = false, ms = t - at })
    at = t
  end
end
-- Up to the effect starting. Nothing to respond with: it follows its
-- activation (`cast` ms long). `which`: the monster it asks for.
local function resolves(cast, which)
  wait = cast or 1110
  while prompt().detail:find("cause: Chain") do
    settle()
    wait = 0
    pass()
  end
  if which then
    settle()
    wait = 0
    pick(which)
  end
end
local function done() pass_until(0, "Idle") end

activate("Fissure")
resolves(nil, mon(1, 0))
during("shatter", { 200, 290, 360, 520, 800 })
done()
expect_card(mon(1, 0), nil)
activate("Mystical Space Typhoon", { st(1, 1) })
resolves(1430)
during("twister", { 200, 400, 500, 600, 700, 900 })
done()
expect_card(st(1, 1), nil)
activate("Dust Tornado", { st(1, 2) })
resolves(1370)
during("cut", { 150, 310, 400, 480, 620, 900 })
-- It asks whether to Set a card too.
if prompt().kind == "Ask" then act('{"Answer":{"yes":false}}') end
done()
expect_card(st(1, 2), nil)
activate("Axe of Despair", { mon(1, 1) })
done()
activate("Smashing Ground")
resolves(nil, mon(1, 1))
during("equipped", { 200, 380, 550, 750, 950 })
done()
expect_card(mon(1, 1), nil)
activate("Raigeki")
resolves()
during("raigeki", { 100, 170, 260, 420, 600, 900 })
done()
expect_card(mon(1, 3), nil)
activate("Scapegoat")
done()
activate("Heavy Storm")
resolves()
during("storm", { 310, 470, 600, 800 })
done()
activate("Dark Hole")
resolves()
during("hole", { 200, 500, 700, 900, 1100, 1240, 1400, 1650 })
done()
shot "after"
expect_card(mon(0, 1), nil)
