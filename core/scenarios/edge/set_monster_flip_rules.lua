scenario {
  name = "A monster set this turn can't be Flip Summoned until next turn",
  p0 = {
    hand = { "Celtic Guardian" },
    monsters = { { "Mystical Elf", "set", zone = 4 } },
  },
}
set "Celtic Guardian"
local zone
for z = 0, 3 do
  if name_at(mon(0, z)) == "Celtic Guardian" then zone = z end
end
expect(zone ~= nil, "Celtic Guardian was set")
expect_cannot("flip", zone)
expect_can("flip", 4)
shot "set"
end_turn()
phase "Main1"
end_turn()
phase "Main1"
expect_eq(turn(), 4, "turn")
expect_can("flip", zone)
flip(zone)
pass_until(0, "Idle")
expect_eq(card(mon(0, zone)).pos, "atk", "flipped into Attack Position")
