-- What changes a monster on the field: Equip Cards (the first, one more, one
-- of the opponent's), ATK/DEF up, traded and for several at once, battle
-- positions, and control taken and given back.
scenario {
  name = "monster_changes",
  desc = "equips, ATK/DEF, positions and control",
  p0 = {
    hand = { "Axe of Despair", "Malevolent Nuzzler", "Rush Recklessly", "Shield & Sword", "Change of Heart", "Book of Moon", "Mystical Space Typhoon" },
    monsters = { { 46986414, zone = 1 }, { "Celtic Guardian", zone = 3 } },
  },
  p1 = {
    hand = { "Paralyzing Potion" },
    monsters = { { "Mystical Elf", "def", zone = 1 }, { "Vorse Raider", zone = 3 } },
  },
}
-- Past our own chance to respond: the effect starts.
local function resolves()
  settle()
  if prompt().kind == "Window" then pass() end
end
local function done() pass_until(0, "Idle") end
-- Where a player's `name` is among their Spells & Traps.
local function placed(name)
  for z = 0, 4 do
    local c = card(st(0, z))
    if c and c.name == name then return st(0, z) end
  end
  error(name .. " isn't on the field")
end
local function during(name, times)
  local at = 0
  for _, t in ipairs(times) do
    shot(name .. " " .. t, { settle = false, ms = t - at })
    at = t
  end
end
activate("Axe of Despair", { mon(0, 1) })
resolves()
during("equip", { 100, 400, 620, 1000, 1300 })
done()
expect_eq(card(mon(0, 1)).atk, 3500)
shot "equipped"
activate("Malevolent Nuzzler", { mon(0, 1) })
resolves()
during("second", { 300, 640, 900, 1200 })
done()
shot("two", { hover = mon(0, 1) })
activate("Mystical Space Typhoon", { placed "Axe of Despair" })
resolves()
during("lost", { 160, 420, 550, 900 })
done()
shot("one again", { hover = placed "Malevolent Nuzzler" })
activate("Rush Recklessly", { mon(0, 3) })
resolves()
during("up", { 150, 420, 800 })
done()
activate("Shield & Sword")
resolves()
during("swap", { 150, 420, 800 })
done()
shot "swapped"
change_position(1)
during("defense", { 120, 300, 480 })
done()
change_position(3)
shot "both in defense"
done()
activate("Change of Heart", { mon(1, 3) })
resolves()
during("taken", { 350, 600, 900, 1250, 1450 })
done()
shot "borrowed"
activate("Book of Moon", { mon(1, 1) })
resolves()
during("moon", { 120, 300 })
done()
shot "before the turn ends"
end_turn()
during("given back", { 300, 600, 800 })
