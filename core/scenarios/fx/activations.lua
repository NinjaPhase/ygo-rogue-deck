-- Activations: Spell, targeting, Trap, monster effects with and without a
-- target, a new Field Spell, and a Spell negated (stamped, then broken).
scenario {
  name = "activations",
  desc = "every kind of activation, then a Raigeki negated by Magic Jammer",
  p0 = {
    hand = { "Pot of Greed", "Mystical Space Typhoon", "Breaker the Magical Warrior", "Umi", "Raigeki" },
    field = "Yami",
    monsters = { { "Marauding Captain", zone = 0 } },
    spell_traps = { { "Jar of Greed", zone = 0 } },
  },
  p1 = {
    hand = { "Sangan" },
    monsters = { { "Vorse Raider", zone = 3 } },
    spell_traps = { { "Trap Hole", zone = 1 }, { "Negate Attack", zone = 2 }, { "Magic Jammer", zone = 3 } },
  },
}
full_chain(1, true)
local function done() pass_until(0, "Idle") end
activate("Pot of Greed")
shot("spell", { settle = false, ms = 1270 })
done()
activate("Mystical Space Typhoon", { st(1, 1) })
shot("target", { settle = false, ms = 1200 })
done()
expect_card(st(1, 1), nil)
activate("Jar of Greed")
shot("trap", { settle = false, ms = 350 })
done()
summon("Breaker the Magical Warrior")
if prompt().kind == "ChooseTargets" then
  shot "summoned"
  activate("Breaker the Magical Warrior")
  shot("burst", { settle = false, ms = 520 })
end
done()
activate("Breaker the Magical Warrior", { st(1, 2) })
shot("bolt", { settle = false, ms = 600 })
done()
expect_card(st(1, 2), nil)
activate("Umi")
shot("wave", { settle = false, ms = 1820 })
done()
activate("Raigeki")
pass_until(1, "Window")
activate("Magic Jammer", { hand_ref(1, 0) })
shot("chained", { settle = false, ms = 1720 })
done()
shot "after"
expect(grave(0):has("Raigeki"), "Raigeki is in the Graveyard")
expect_card(mon(1, 3), "Vorse Raider")
