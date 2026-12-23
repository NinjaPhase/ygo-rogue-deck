-- A Field Spell takes over as it resolves, behind a wave over the whole
-- field; negated by Magic Jammer, it never does.
scenario {
  name = "field spell wave",
  desc = "Umi over Yami, then Forest negated",
  p0 = { hand = { "Umi", "Forest" }, field = "Yami", monsters = { { "Celtic Guardian", zone = 2 } } },
  p1 = { hand = { "Sangan" }, monsters = { { "Mystical Elf", zone = 1 } }, spell_traps = { { "Magic Jammer", zone = 1 } } },
}
full_chain(1, true)
activate("Umi")
shot("rises", { settle = false, ms = 1140 })
shot("drops", { settle = false, ms = 520 })
shot "activated, still Yami"
pass()
for i = 1, 5 do shot("wave " .. i, { settle = false, ms = 210 }) end
pass_until(0, "Idle")
shot "Umi"
activate("Forest")
pass_until(1, "Window")
activate("Magic Jammer", { hand_ref(1, 0) })
shot("jammed", { settle = false, ms = 3120 })
pass_until(0, "Idle")
shot "no field"
expect(grave(0):has("Forest"), "Forest is in the Graveyard")
expect_card(field_zone(0), nil)
