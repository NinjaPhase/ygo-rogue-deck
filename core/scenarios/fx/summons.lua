scenario {
  name = "Summons and Sets each arrive in their own way",
  desc = "Mid-effect pictures of a Tribute Summon, a Set, a Flip Summon, a Ritual Summon (Tributes from the hand and the field) and a Special Summon.",
  p0 = {
    hand = { "Blue-Eyes White Dragon", "Trap Hole", "Black Luster Ritual", "Black Luster Soldier", "Summoned Skull", "Monster Reborn" },
    monsters = { { "Celtic Guardian", zone = 0 }, { "Silver Fang", zone = 1 }, { "Giant Soldier of Stone", "set", zone = 3 }, { "Sangan", zone = 4 } },
    grave = { "Gemini Elf" },
  },
}
summon("Blue-Eyes White Dragon", { 1, 0 })
expect_card(mon(0, 1), "Blue-Eyes White Dragon", "in the first Tribute's zone")
shot("tributes stacked", { settle = false, ms = 600 })
shot("the stack broken", { settle = false, ms = 500 })
expect(grave(0):has "Silver Fang", "tributed")
set_spell("Trap Hole")
shot("set, locked on", { settle = false, ms = 460 })
flip(3)
shot("light under it", { settle = false, ms = 350 })
shot "flipped"
activate("Monster Reborn", { gy(0, 0) })
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
shot("out of the gate", { settle = false, ms = 600 })
shot "revived"
activate("Black Luster Ritual")
local skull = hand(0)
for i = 1, #skull do if skull[i] == "Summoned Skull" then pick(hand_ref(0, i - 1)) end end
pick(mon(0, 4))
if prompt().kind == "Pick" then pass() end
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
shot("their Level stars", { settle = false, ms = 1100 })
expect_event { name = "RitualSummon", card = "Black Luster Soldier" }
shot "after"
