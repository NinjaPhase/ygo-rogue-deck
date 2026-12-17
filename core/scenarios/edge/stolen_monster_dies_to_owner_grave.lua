scenario {
  name = "A monster taken with Change of Heart goes to its owner's GY",
  desc = "Take Celtic Guardian with Change of Heart and crash it into Summoned Skull. It goes to the opponent's (owner's) Graveyard, and the End Phase has nothing to give back.",
  p0 = { hand = { "Change of Heart" } },
  p1 = { monsters = { { "Celtic Guardian" }, { "Summoned Skull" } } },
}
activate("Change of Heart", { mon(1, 0) })
pass_until(0, "Idle")
local zone
for z = 0, 4 do
  if name_at(mon(0, z)) == "Celtic Guardian" then zone = z end
end
expect(zone ~= nil, "Celtic Guardian is on p0's side")
shot "taken"
phase "Battle"
attack(zone, 1)
pass_until(0, "Idle")
shot "after the battle"
expect(grave(1):has "Celtic Guardian", "it went to its owner's GY")
expect(not grave(0):has "Celtic Guardian", "not to the controller's GY")
expect_lp(6900, 8000)
end_turn()
expect_eq(turn(), 3, "turn")
expect_card(mon(1, 0), nil, "nothing came back to p1's zone")
expect_card(mon(1, 1), "Summoned Skull", "Skull is still there")
