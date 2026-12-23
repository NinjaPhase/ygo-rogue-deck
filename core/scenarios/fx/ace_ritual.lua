-- An ace's Ritual Summon (earth), then one from the hand (Black Luster
-- Soldier - Envoy of the Beginning), and one Flip Summoned.
scenario {
  name = "An ace is Ritual Summoned: the meteor leaves its card",
  desc = "Black Luster Soldier",
  p0 = {
    hand = { "Black Luster Ritual", "Black Luster Soldier", "Summoned Skull", "Gilford the Lightning", "Black Luster Soldier - Envoy of the Beginning" },
    monsters = { { "Sangan", zone = 4 }, { "Castle of Dark Illusions", "set", zone = 1 } },
    grave = { "Mystical Elf", "Kuriboh" },
  },
}
activate("Black Luster Ritual")
local skull = hand(0)
for i = 1, #skull do if skull[i] == "Summoned Skull" then pick(hand_ref(0, i - 1)) end end
pick(mon(0, 4))
if prompt().kind == "Pick" then pass() end
pass_until(0, "ChoosePosition")
act('{"ChoosePosition":{"defense":false}}')
for i = 1, 24 do shot("ritual " .. i, { settle = false, ms = 180 }) end
