scenario {
  name = "Blind Destruction rolls a die in the Standby Phase, shown tumbling",
  desc = "The die animation: a die drops, tumbles through faces and lands on the roll.",
  active = 1,
  p0 = { spell_traps = { { "Blind Destruction", "up" } } },
  p1 = { monsters = { { "Kuriboh" }, { "Celtic Guardian" }, { "Skull Servant" } } },
}
end_turn()
-- Step on until the roll (each step lets the last one's effects finish).
local rolled = false
for _ = 1, 10 do
  for _, e in ipairs(events()) do
    if e.name == "DiceRolled" then rolled = true end
  end
  if rolled then break end
  if can("Pass") then pass() else next_phase() end
end
expect(rolled, "Blind Destruction rolled in the Standby Phase")
-- Pictures through the roll (after the card is shown).
shot("die 1", { settle = false, ms = 1100 })
for i = 2, 6 do
  shot("die " .. i, { settle = false, ms = 250 })
end
shot "after"
