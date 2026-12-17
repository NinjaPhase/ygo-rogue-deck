scenario {
  name = "Turn timers and Spell Counters: badges, and the pop when they change",
  desc = "Swords of Revealing Light gets a gold timer plate (3 turns), Ekibyo Drakmord one too (2) and its monster a skull tag; Royal Magical Library gains a Spell Counter for each Spell (a cyan chip, +1 rising). When the opponent's turn ends, Swords and the skull count down together (-1). See docs/design/ui-themes/counters.js.",
  p0 = { hand = { "Swords of Revealing Light", "Ekibyo Drakmord" }, monsters = { { "Breaker the Magical Warrior" } } },
  p1 = { monsters = { { "Royal Magical Library" }, { 46986414 } } },
}
activate "Swords of Revealing Light"
pass_until(0, "Idle")
shot "swords up, library 1"
activate("Ekibyo Drakmord", { mon(1, 1) })
pass_until(0, "Idle")
shot("library +1", { settle = false, ms = 100 })
shot("library +1 later", { settle = false, ms = 250 })
shot "drakmord up, library 2"
end_turn()
end_turn()
-- The opponent's End Phase: Swords and Drakmord's monster count down.
for i = 1, 6 do
  shot("tick " .. i, { settle = false, ms = 200 })
end
shot "after the tick"
